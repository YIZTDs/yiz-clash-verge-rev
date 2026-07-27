/// The traffic takeover method selected once during YIZ Edition startup.
///
/// TUN and system proxy are deliberately mutually exclusive for the entire
/// launch. A later service recovery is not allowed to change this outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(feature = "yiz-edition"), allow(dead_code))]
pub enum StartupNetworkOutcome {
    Tun,
    SystemProxyFallback,
}

impl StartupNetworkOutcome {
    #[cfg_attr(not(feature = "yiz-edition"), allow(dead_code))]
    pub const fn config_flags(self) -> (bool, bool) {
        match self {
            Self::Tun => (true, false),
            Self::SystemProxyFallback => (false, true),
        }
    }
}

/// Select the safe traffic takeover method for this launch.
///
/// Administrators can run TUN through an elevated sidecar, while a
/// non-administrator must have a fully Ready service before TUN is enabled.
#[cfg_attr(not(feature = "yiz-edition"), allow(dead_code))]
pub const fn select_startup_network_outcome(is_admin: bool, service_ready: bool) -> StartupNetworkOutcome {
    if is_admin || service_ready {
        StartupNetworkOutcome::Tun
    } else {
        StartupNetworkOutcome::SystemProxyFallback
    }
}

#[cfg(test)]
mod tests {
    use super::{StartupNetworkOutcome, select_startup_network_outcome};

    #[test]
    fn administrator_launch_selects_tun_without_a_ready_service() {
        assert_eq!(select_startup_network_outcome(true, false), StartupNetworkOutcome::Tun);
    }

    #[test]
    fn non_administrator_launch_requires_a_ready_service_for_tun() {
        assert_eq!(select_startup_network_outcome(false, true), StartupNetworkOutcome::Tun);
        assert_eq!(
            select_startup_network_outcome(false, false),
            StartupNetworkOutcome::SystemProxyFallback
        );
    }

    #[test]
    fn outcomes_keep_tun_and_system_proxy_mutually_exclusive() {
        assert_eq!(StartupNetworkOutcome::Tun.config_flags(), (true, false));
        assert_eq!(StartupNetworkOutcome::SystemProxyFallback.config_flags(), (false, true));
    }
}
