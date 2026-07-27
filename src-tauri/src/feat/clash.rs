use crate::{
    config::Config,
    core::{CoreManager, handle, tray},
    feat::clean_async,
    process::AsyncHandler,
    utils::{self, resolve::reset_resolve_done},
};
use clash_verge_logging::{Type, logging, logging_error};
use serde_yaml_ng::{Mapping, Value};
use smartstring::alias::String;

/// Converts App-controlled mode requests into the effective core mode.
///
/// In YIZ Edition, global mode is a disabled outbound mode. The core still
/// understands it for external-controller clients, but App requests always
/// fall back to rule mode.
#[cfg(feature = "yiz-edition")]
pub fn effective_clash_mode(requested_mode: &str) -> &str {
    if requested_mode.trim().eq_ignore_ascii_case("global") {
        return "rule";
    }

    requested_mode
}

#[cfg(not(feature = "yiz-edition"))]
pub const fn effective_clash_mode(requested_mode: &str) -> &str {
    requested_mode
}

/// Restart the Clash core
pub async fn restart_clash_core() {
    match CoreManager::global().restart_core().await {
        Ok(_) => {
            handle::Handle::refresh_clash();
            handle::Handle::notice_message("set_config::ok", "ok");
        }
        Err(err) => {
            handle::Handle::notice_message("set_config::error", format!("{err}"));
            logging!(error, Type::Core, "{err}");
        }
    }
}

/// Restart the application
pub async fn restart_app() {
    logging!(debug, Type::System, "启动重启应用流程");
    // 设置退出标志
    handle::Handle::global().set_is_exiting();

    utils::server::shutdown_embedded_server();
    Config::apply_all_and_save_file().await;

    logging!(info, Type::System, "开始异步清理资源");
    let cleanup_result = clean_async().await;

    logging!(
        info,
        Type::System,
        "资源清理完成，退出代码: {}",
        if cleanup_result { 0 } else { 1 }
    );

    reset_resolve_done();
    let app_handle = handle::Handle::app_handle();
    app_handle.restart();
}

fn after_change_clash_mode() {
    AsyncHandler::spawn(move || async {
        let mihomo = handle::Handle::mihomo().await;
        match mihomo.get_connections().await {
            Ok(connections) => {
                if let Some(connections_array) = connections.connections {
                    for connection in connections_array {
                        let _ = mihomo.close_connection(&connection.id).await;
                    }
                    drop(mihomo);
                }
            }
            Err(err) => {
                logging!(error, Type::Core, "Failed to get connections: {err}");
            }
        }
    });
}

/// Change Clash mode (rule/global/direct/script).
pub async fn change_clash_mode(mode: String) {
    let effective_mode = effective_clash_mode(&mode);
    #[cfg(feature = "yiz-edition")]
    if effective_mode != mode.as_str() {
        logging!(
            warn,
            Type::ProxyMode,
            "YIZ mode fallback: requested={mode:?}, effective={effective_mode:?}"
        );
    }

    let mut mapping = Mapping::new();
    mapping.insert(Value::from("mode"), Value::from(effective_mode));
    // Convert YAML mapping to JSON Value
    let json_value = serde_json::json!({
        "mode": effective_mode
    });
    logging!(debug, Type::Core, "change clash mode to {effective_mode}");
    match handle::Handle::mihomo().await.patch_base_config(&json_value).await {
        Ok(_) => {
            // 更新订阅
            let clash = Config::clash().await;
            clash.edit_draft(|d| d.patch_config(&mapping));
            clash.apply();

            let clash_data = clash.data_arc();
            let save_result = clash_data.save_config().await;
            #[cfg(feature = "yiz-edition")]
            {
                // Persistence failures must not undo the safe in-memory state.
                logging_error!(Type::Config, save_result);
                handle::Handle::refresh_clash();
                logging_error!(Type::Tray, tray::Tray::global().update_menu().await);
                logging_error!(
                    Type::Tray,
                    tray::Tray::global()
                        .update_icon(&Config::verge().await.data_arc())
                        .await
                );
            }
            #[cfg(not(feature = "yiz-edition"))]
            if save_result.is_ok() {
                handle::Handle::refresh_clash();
                logging_error!(Type::Tray, tray::Tray::global().update_menu().await);
                logging_error!(
                    Type::Tray,
                    tray::Tray::global()
                        .update_icon(&Config::verge().await.data_arc())
                        .await
                );
            }

            let is_auto_close_connection = Config::verge().await.data_arc().auto_close_connection.unwrap_or(false);
            if is_auto_close_connection {
                after_change_clash_mode();
            }
        }
        Err(err) => {
            logging!(error, Type::Core, "{err}");
        }
    }
}

/// Test delay to a URL through proxy.
/// HTTPS: measures TLS handshake time. HTTP: measures HEAD round-trip time.
pub async fn test_delay(url: String) -> anyhow::Result<u32> {
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::TcpStream;
    use tokio::time::Instant;

    let parsed = tauri::Url::parse(&url)?;
    let is_https = parsed.scheme() == "https";
    let host = parsed
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("Invalid URL: no host"))?
        .to_string();
    let port = parsed.port().unwrap_or(if is_https { 443 } else { 80 });

    let verge = Config::verge().await.latest_arc();
    let proxy_enabled = verge.enable_system_proxy.unwrap_or(false) || verge.enable_tun_mode.unwrap_or(false);
    let proxy_port = if proxy_enabled {
        Some(match verge.verge_mixed_port {
            Some(p) => p,
            None => Config::clash().await.data_arc().get_mixed_port(),
        })
    } else {
        None
    };

    tokio::time::timeout(Duration::from_secs(10), async {
        let start = Instant::now();

        if is_https {
            let stream = match proxy_port {
                Some(pp) => {
                    let mut s = TcpStream::connect(format!("127.0.0.1:{pp}")).await?;
                    s.write_all(format!("CONNECT {host}:{port} HTTP/1.1\r\nHost: {host}:{port}\r\n\r\n").as_bytes())
                        .await?;
                    let mut buf = [0u8; 1024];
                    let n = s.read(&mut buf).await?;
                    if !std::str::from_utf8(&buf[..n]).unwrap_or("").contains("200") {
                        return Err(anyhow::anyhow!("Proxy CONNECT failed"));
                    }
                    s
                }
                None => TcpStream::connect(format!("{host}:{port}")).await?,
            };
            let root_store = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
            let config =
                rustls::ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                    .with_safe_default_protocol_versions()?
                    .with_root_certificates(root_store)
                    .with_no_client_auth();
            let connector = tokio_rustls::TlsConnector::from(Arc::new(config));
            let server_name = rustls::pki_types::ServerName::try_from(host.as_str())
                .map_err(|_| anyhow::anyhow!("Invalid DNS name: {host}"))?
                .to_owned();
            connector.connect(server_name, stream).await?;
        } else {
            let (mut stream, req) = match proxy_port {
                Some(pp) => (
                    TcpStream::connect(format!("127.0.0.1:{pp}")).await?,
                    format!("HEAD {url} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
                ),
                None => (
                    TcpStream::connect(format!("{host}:{port}")).await?,
                    format!("HEAD / HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
                ),
            };
            stream.write_all(req.as_bytes()).await?;
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf).await?;
        }

        // frontend treats 0 as timeout
        Ok((start.elapsed().as_millis() as u32).max(1))
    })
    .await
    .unwrap_or(Ok(10000u32))
}

#[cfg(test)]
mod tests {
    use super::effective_clash_mode;

    #[test]
    fn mode_policy_preserves_non_global_requests() {
        for mode in ["rule", "direct", "script", "custom"] {
            assert_eq!(effective_clash_mode(mode), mode);
        }
    }

    #[cfg(feature = "yiz-edition")]
    #[test]
    fn yiz_mode_policy_falls_back_for_global_variants() {
        for mode in ["global", "GLOBAL", "GlObAl", " global "] {
            assert_eq!(effective_clash_mode(mode), "rule");
        }
    }

    #[cfg(not(feature = "yiz-edition"))]
    #[test]
    fn generic_mode_policy_preserves_global_variants() {
        for mode in ["global", "GLOBAL", "GlObAl", " global "] {
            assert_eq!(effective_clash_mode(mode), mode);
        }
    }
}
