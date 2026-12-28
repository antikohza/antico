use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static KEEP_AWAKE_ACTIVE: AtomicBool = AtomicBool::new(false);
static ACTIVE_COUNT: AtomicUsize = AtomicUsize::new(0);

pub fn is_globally_active() -> bool {
    KEEP_AWAKE_ACTIVE.load(Ordering::SeqCst)
}

fn mark_active() {
    ACTIVE_COUNT.fetch_add(1, Ordering::SeqCst);
    KEEP_AWAKE_ACTIVE.store(true, Ordering::SeqCst);
}

fn mark_inactive() {
    let mut cur = ACTIVE_COUNT.load(Ordering::SeqCst);
    loop {
        if cur == 0 {
            KEEP_AWAKE_ACTIVE.store(false, Ordering::SeqCst);
            return;
        }
        match ACTIVE_COUNT.compare_exchange_weak(
            cur,
            cur - 1,
            Ordering::SeqCst,
            Ordering::SeqCst,
        ) {
            Ok(1) => {
                KEEP_AWAKE_ACTIVE.store(false, Ordering::SeqCst);
                return;
            }
            Ok(_) => return,
            Err(next) => cur = next,
        }
    }
}

/// RAII guard that keeps the system (CPU + network) awake while allowing the
/// display to turn off normally. Cleans up automatically on drop.
pub struct KeepAwakeGuard {
    active: bool,
    inner: PlatformGuard,
}

impl KeepAwakeGuard {
    pub fn start(enabled: bool) -> Self {
        if !enabled {
            return Self {
                active: false,
                inner: PlatformGuard::Disabled,
            };
        }
        let inner = PlatformGuard::start();
        let active = inner.is_active();
        if active {
            mark_active();
        }
        Self { active, inner }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl Drop for KeepAwakeGuard {
    fn drop(&mut self) {
        self.inner.stop();
        if self.active {
            self.active = false;
            mark_inactive();
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::sync::{Arc, Condvar, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
    };

    const REASSERT_INTERVAL: Duration = Duration::from_secs(30);

    pub enum PlatformGuard {
        Disabled,
        Active {
            stop: Arc<(Mutex<bool>, Condvar)>,
            thread: Option<JoinHandle<()>>,
        },
    }

    impl PlatformGuard {
        pub fn start() -> Self {
            let stop = Arc::new((Mutex::new(false), Condvar::new()));
            let stop_bg = Arc::clone(&stop);

            match thread::Builder::new()
                .name("antico-keepawake".to_string())
                .spawn(move || {
                    let flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
                    let (lock, cvar) = &*stop_bg;

                    let prev = unsafe { SetThreadExecutionState(flags) };
                    if prev == 0 {
                        tracing::warn!("SetThreadExecutionState failed to assert keep-awake");
                    }

                    let mut guard = match lock.lock() {
                        Ok(g) => g,
                        Err(poisoned) => poisoned.into_inner(),
                    };
                    while !*guard {
                        let (g, _) = match cvar.wait_timeout(guard, REASSERT_INTERVAL) {
                            Ok(res) => res,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                        guard = g;
                        if !*guard {
                            let prev = unsafe { SetThreadExecutionState(flags) };
                            if prev == 0 {
                                tracing::warn!("SetThreadExecutionState re-assert failed");
                            }
                        }
                    }

                    unsafe {
                        SetThreadExecutionState(ES_CONTINUOUS);
                    }
                }) {
                Ok(handle) => Self::Active {
                    stop,
                    thread: Some(handle),
                },
                Err(err) => {
                    tracing::warn!(%err, "failed to spawn keep-awake thread");
                    Self::Disabled
                }
            }
        }

        pub fn is_active(&self) -> bool {
            matches!(self, Self::Active { .. })
        }

        pub fn stop(&mut self) {
            if let Self::Active { stop, thread } = self {
                let (lock, cvar) = &**stop;
                {
                    let mut guard = match lock.lock() {
                        Ok(g) => g,
                        Err(poisoned) => poisoned.into_inner(),
                    };
                    *guard = true;
                    cvar.notify_all();
                }
                if let Some(handle) = thread.take() {
                    let _ = handle.join();
                }
            }
        }
    }
}

#[cfg(unix)]
mod platform {
    use std::path::Path;
    use std::process::{Child, Command, Stdio};

    const CAFFEINATE_PATH: &str = "/usr/bin/caffeinate";

    pub enum PlatformGuard {
        Disabled,
        Active { child: Option<Child> },
    }

    impl PlatformGuard {
        pub fn start() -> Self {
            if !Path::new(CAFFEINATE_PATH).exists() {
                tracing::debug!("{} not found; keep-awake inactive", CAFFEINATE_PATH);
                return Self::Disabled;
            }
            let pid = std::process::id().to_string();
            match Command::new(CAFFEINATE_PATH)
                .args(["-i", "-s", "-w", &pid])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => Self::Active { child: Some(child) },
                Err(err) => {
                    tracing::warn!(%err, "failed to spawn caffeinate");
                    Self::Disabled
                }
            }
        }

        pub fn is_active(&self) -> bool {
            matches!(self, Self::Active { child: Some(_) })
        }

        pub fn stop(&mut self) {
            if let Self::Active { child } = self {
                if let Some(mut c) = child.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
        }
    }
}

#[cfg(not(any(windows, unix)))]
mod platform {
    pub enum PlatformGuard {
        Disabled,
    }

    impl PlatformGuard {
        pub fn start() -> Self {
            Self::Disabled
        }
        pub fn is_active(&self) -> bool {
            false
        }
        pub fn stop(&mut self) {}
    }
}

use platform::PlatformGuard;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prevent_sleep_defaults_to_true() {
        let cfg: crate::config::AnticoConfig =
            serde_json::from_str(r#"{"node_id":"n","peer_url":"https://x"}"#).unwrap();
        assert!(cfg.prevent_sleep);

        let disabled: crate::config::AnticoConfig =
            serde_json::from_str(r#"{"node_id":"n","peer_url":"https://x","prevent_sleep":false}"#)
                .unwrap();
        assert!(!disabled.prevent_sleep);
    }

    #[test]
    fn disabled_guard_is_inactive() {
        let guard = KeepAwakeGuard::start(false);
        assert!(!guard.is_active());
        drop(guard);
    }

    #[test]
    fn drop_cleans_up_safely() {
        let before = ACTIVE_COUNT.load(Ordering::SeqCst);
        let guard = KeepAwakeGuard::start(true);
        let was_active = guard.is_active();
        #[cfg(target_os = "macos")]
        {
            assert!(was_active, "caffeinate should be available and active on macOS");
        }
        if was_active {
            assert!(is_globally_active());
            assert_eq!(ACTIVE_COUNT.load(Ordering::SeqCst), before + 1);
        }
        drop(guard);
        assert_eq!(ACTIVE_COUNT.load(Ordering::SeqCst), before);
        if before == 0 {
            assert!(!is_globally_active());
        }
    }
}
