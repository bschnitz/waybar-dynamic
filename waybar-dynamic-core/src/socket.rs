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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_path_uses_xdg_runtime_dir() {
        unsafe { env::set_var("XDG_RUNTIME_DIR", "/run/user/1000") };
        let path = socket_path("test");
        assert_eq!(path, PathBuf::from("/run/user/1000/waybar-dynamic-test.sock"));
        unsafe { env::remove_var("XDG_RUNTIME_DIR") };
    }

    #[test]
    fn socket_path_falls_back_to_tmp() {
        unsafe { env::remove_var("XDG_RUNTIME_DIR") };
        let path = socket_path("fallback");
        assert_eq!(path, PathBuf::from("/tmp/waybar-dynamic-fallback.sock"));
    }

    #[test]
    fn socket_path_includes_name() {
        unsafe { env::set_var("XDG_RUNTIME_DIR", "/tmp") };
        let path = socket_path("my_widgets");
        assert!(path.to_string_lossy().contains("my_widgets"));
    }
}
