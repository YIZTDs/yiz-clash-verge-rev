# P0 service and TUN startup design

## Scope

This design contains two release-blocking changes:

1. Bind the IPC client and bundled service executables to upstream release `v2.3.3`.
2. Decide between TUN mode and system proxy mode only after the required startup capability is known.

The existing automatic service reinstall behavior and runtime service-loss behavior remain unchanged.

## Fixed service bundle

Add a checked-in service bundle manifest under `scripts/`. It is the build-time source of truth and contains:

- client package version `2.3.3`;
- upstream release tag `v2.3.3`;
- expected Cargo git revision for that tag;
- archive name and SHA-256 for every supported build target;
- SHA-256 for the three extracted service executables.

Change the Rust dependency to request version `2.3.3` from tag `v2.3.3`, then regenerate `Cargo.lock`. Before resolving resources, `prebuild.mjs` must assert that the locked package version and git revision match the manifest.

Replace the architecture rolling release downloads with the immutable archive URL:

```text
https://github.com/clash-verge-rev/clash-verge-service-ipc/releases/download/v2.3.3/
clash-verge-service-ipc-v2.3.3-{target}.{zip|tar.gz}
```

Resource resolution follows these rules:

1. If all three destination executables match the manifest, reuse them.
2. Otherwise download the target archive into a temporary directory.
3. Verify the archive SHA-256 before extraction.
4. Extract all three executables and verify their individual SHA-256 values.
5. Replace the destination executables only after every verification succeeds.
6. Fail the build on a missing manifest entry, Cargo mismatch, download mismatch, archive mismatch, or executable mismatch.

`--force` forces a fresh download but never bypasses verification.

## Startup outcome

Represent the one-time decision explicitly:

```rust
enum StartupNetworkOutcome {
    Tun,
    SystemProxyFallback,
}
```

The outcome maps to persisted configuration as follows:

| Outcome               | `enable_tun_mode` | `enable_system_proxy` |
| --------------------- | ----------------: | --------------------: |
| `Tun`                 |            `true` |               `false` |
| `SystemProxyFallback` |           `false` |                `true` |

Apply and save both fields together. Do not update the tray during this step because the tray and window have not been created yet.

## Readiness policy

Administrator launches do not depend on the service:

```text
is_admin
→ StartupNetworkOutcome::Tun
```

Non-administrator launches use the existing service-manager semantics:

```text
wait up to 3 seconds for the IPC path, polling every 200 ms
→ ServiceManager::init()
→ ServiceManager::refresh()
→ current() == ServiceStatus::Ready
```

Only the final `Ready` state selects TUN. A missing IPC path, connection failure, version mismatch that cannot be repaired, cancelled elevation, failed install, or non-Ready manager state selects system proxy fallback.

The three-second window covers waiting for the IPC path. An automatic version upgrade that begins after the path appears waits for its existing uninstall/install operation to finish or fail.

Do not add the 2.3.3 `/status` endpoint to P0. Do not use the shallower `is_service_available()` result as the startup gate.

## Startup ordering

The YIZ startup sequence becomes:

```text
load and migrate base configuration
→ configure the IPC client
→ resolve StartupNetworkOutcome
→ apply and persist both network-mode switches
→ generate and validate the final configuration
→ create the main window
→ initialize the core manager
→ apply system proxy state
```

Move the current YIZ TUN initialization out of its shallow availability check. The later generic service-manager initialization must not repeat the same startup repair attempt after the YIZ policy has already resolved it.

The core manager continues to select service mode only from `ServiceStatus::Ready`. Therefore:

- administrator TUN without a Ready service starts the core as an elevated sidecar;
- non-administrator TUN with a Ready service starts the core through the service;
- fallback starts the core as a normal sidecar and then enables system proxy.

Create the main window only after the startup outcome has been persisted. This prevents the frontend availability effect and backend startup policy from racing to write `enable_tun_mode`.

## Degraded behavior

When startup selects `SystemProxyFallback`:

- start normally with TUN disabled;
- enable system proxy after the core is listening;
- show one notice that the service was not ready and this launch is using system proxy;
- do not automatically enable TUN if the service becomes available later;
- allow the user to enable TUN manually once the existing UI considers it available;
- retry the normal startup policy on the next App launch.

This fallback applies only to startup. Existing runtime handling for a service that becomes unavailable after startup is unchanged.

## File-level changes

### `src-tauri/Cargo.toml` and `Cargo.lock`

- Change `clash_verge_service_ipc` to version and tag `2.3.3` / `v2.3.3`.
- Lock the revision behind the upstream tag.

### `scripts/prebuild.mjs`

- Port the upstream versioned service-bundle extraction shape.
- Replace dynamic `latest` resolution with the checked-in manifest.
- Validate Cargo lock data, archive SHA-256, and executable SHA-256.
- Replace stale local service resources automatically.

### `scripts/service-bundle-manifest.json`

- Add the fixed upstream version, revision, target archives, and checksums.
- Treat absent targets as unsupported builds.

### `src-tauri/src/config/config.rs`

- Replace `yiz_init_tun_mode()` with the one-time startup outcome resolver.
- Remove the YIZ startup decision's dependency on `is_service_available()`.
- Persist the mutually exclusive TUN/system-proxy fields before final config generation.

### `src-tauri/src/utils/resolve/mod.rs`

- Ensure the YIZ service readiness decision happens before `init_window()`.
- Avoid a second service-manager initialization after the decision.
- Preserve the order of core initialization before applying system proxy.

### `src-tauri/src/core/service.rs`

- Reuse `ServiceManager::init()`, `refresh()`, and `ServiceStatus::Ready`.
- Add only the bounded startup orchestration needed to wait for an IPC path and return the final Ready result.
- Do not change automatic reinstall semantics in P0.

### Frontend

- No new readiness definition or automatic recovery loop.
- Keep runtime service-loss behavior unchanged.
- Ensure the startup fallback notice is emitted once after the window can receive it.

## Verification matrix

| Scenario                                           | Expected startup result                               |
| -------------------------------------------------- | ----------------------------------------------------- |
| Administrator, service missing                     | TUN on, system proxy off, sidecar core                |
| Non-administrator, matching 2.3.3 service Ready    | TUN on, system proxy off, service core                |
| Non-administrator, 2.1.3 service, upgrade succeeds | One uninstall/install sequence, then TUN on           |
| Non-administrator, upgrade cancelled or fails      | TUN off, system proxy on                              |
| Non-administrator, IPC path absent for 3 seconds   | TUN off, system proxy on                              |
| Service recovers after startup fallback            | Remain on system proxy until manual action or restart |
| Existing local service resources are stale         | Automatically replace them with verified 2.3.3 files  |
| Downloaded archive or executable hash differs      | Build fails before packaging                          |
| Cargo lock version/revision differs from manifest  | Build fails before downloading resources              |

Required checks:

- run the prebuild resolver once with stale resources and once with valid cached resources;
- run `cargo check --locked` with Rust 1.91;
- run Rust tests for the pure outcome mapping and readiness branches;
- build the Windows installer and verify the bundled executable hashes;
- perform non-administrator smoke tests for Ready, successful upgrade, cancelled UAC, and missing-service fallback;
- verify that no second reinstall occurs after a successful 2.3.3 upgrade.
