use std::env;
use std::path::PathBuf;

/// Returns the Unix socket path for a given module instance name.
///
/// The name corresponds to the suffix after `cffi/` in the Waybar config,
/// e.g. `cffi/my-module` → name `"my-module"`.
///
/// Falls back to `/tmp` if `XDG_RUNTIME_DIR` is not set.
pub fn socket_path(name: &str) -> PathBuf {
    let base = env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join(format!("waybar-dynamic-{}.sock", name))
}
