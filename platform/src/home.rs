use std::path::PathBuf;

/// Returns Makepad's shared per-user state directory.
///
/// A non-empty `MAKEPAD_HOME` overrides the default. Otherwise the default is `.makepad`
/// below the user's home directory, with the process temporary directory used
/// only when the platform exposes no home directory. The AI hub has an older
/// copy of this rule and should call this helper when its dependency direction
/// permits it. Apps keep their own per-user state under [`app_state_home`].
pub fn makepad_home() -> PathBuf {
    // An empty MAKEPAD_HOME counts as unset: PathBuf::from("") would make
    // every path below it relative to the current folder.
    if let Some(home) = std::env::var_os("MAKEPAD_HOME").filter(|home| !home.is_empty()) {
        return PathBuf::from(home);
    }
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(temp_dir)
        .join(".makepad")
}

/// `std::env::temp_dir()` that never panics.
///
/// On `wasm32-unknown-unknown` (the web build) std has no filesystem and
/// `std::env::temp_dir()` panics with "no filesystem on this platform". Code that
/// only wants a *name* for a fallback folder (the Makepad home without `HOME`, the
/// screencap folder outside a checkout, the trace-log folder) used to call it at
/// startup and killed the web app before its first frame (Brasa, 18-12-2026:
/// `screen_cap::repo_screencap_dir` reached from `live_annotate::live_edits_dir`).
/// There the path is only a name: every `std::fs` call on it fails with
/// `Unsupported`, which those callers already handle as "folder not available".
/// Elsewhere (WASI included) this is exactly `std::env::temp_dir()`.
///
/// Rule: production code in crates the web build links calls this, never
/// `std::env::temp_dir` (gate: `platform/tests/no_temp_dir_on_web.rs`).
pub fn temp_dir() -> PathBuf {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        PathBuf::from("/tmp")
    }
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    {
        std::env::temp_dir()
    }
}

/// Where an app keeps its own per-user state under the Makepad home.
/// An absolute `MAKEPAD_TEST_HOME` puts that state in the test home's `.makepad`
/// directory. The session's plumbing stays in [`makepad_home`].
/// On 11-27 a lane's live Town signed a name into a box's persistent demo copy.
pub fn app_state_home() -> PathBuf {
    app_state_home_from(std::env::var_os("MAKEPAD_TEST_HOME").map(PathBuf::from), makepad_home)
}

fn app_state_home_from(test_home: Option<PathBuf>, fallback: impl FnOnce() -> PathBuf) -> PathBuf {
    test_home
        .filter(|home| home.is_absolute())
        .map(|home| home.join(".makepad"))
        .unwrap_or_else(fallback)
}

/// Returns the root used by the native key/value storage backend: an absolute
/// `MAKEPAD_STORAGE_DIR` (a test run's own, so it never reads what an earlier run
/// stored), else `storage` in [`app_state_home`].
pub fn storage_dir() -> PathBuf {
    std::env::var_os("MAKEPAD_STORAGE_DIR").map(PathBuf::from).filter(|dir| dir.is_absolute()).unwrap_or_else(|| app_state_home().join("storage"))
}

/// Where an app keeps its own per-user files: `~/Library/Application
/// Support/Makepad/<app>` on macOS, `%APPDATA%\Makepad\<app>` on Windows,
/// `$XDG_DATA_HOME/makepad/<app>` (or `~/.local/share/makepad/<app>`)
/// elsewhere. `None` when the platform names no such base as an absolute
/// path. The directory may not exist yet.
///
/// A test instance (an absolute `MAKEPAD_TEST_HOME`, the test harness's
/// stand-in for the person's home folder) keeps the same layout below that
/// folder instead (`<test home>/.local/share/makepad/<app>`,
/// `<test home>/AppData/Roaming/Makepad/<app>`, ...): a test never reads or
/// writes the machine's own state (preferences, linked devices).
///
/// Overrides for isolated runs (`MUSIC_DATA_DIR` and the like) are the
/// caller's: an app checks its own variable and falls back to this.
pub fn app_data_dir(app: &str) -> Option<PathBuf> {
    let absolute = |var: &str| std::env::var_os(var).map(PathBuf::from).filter(|path| path.is_absolute());
    let test_home = absolute("MAKEPAD_TEST_HOME");
    #[cfg(target_os = "macos")]
    {
        Some(test_home.or_else(|| absolute("HOME"))?.join("Library").join("Application Support").join("Makepad").join(app))
    }
    #[cfg(target_os = "windows")]
    {
        Some(test_home.map(|home| home.join("AppData").join("Roaming")).or_else(|| absolute("APPDATA"))?.join("Makepad").join(app))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let base = match test_home {
            Some(home) => home.join(".local").join("share"),
            None => absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|home| home.join(".local").join("share")))?,
        };
        Some(base.join("makepad").join(app))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_absolute_test_home_redirects_app_state() {
        let configured = || PathBuf::from("configured//makepad-home");
        for (kind, test_home) in [("unset", None), ("relative", Some(PathBuf::from("relative"))), ("empty", Some(PathBuf::new()))] {
            let actual = app_state_home_from(test_home, configured);
            assert_eq!(actual.as_os_str(), configured().as_os_str(), "{kind} test home must preserve the configured Makepad home byte for byte");
        }
        let absolute = PathBuf::from(if cfg!(windows) { r"C:\test-home" } else { "/test-home" });
        assert_eq!(
            app_state_home_from(Some(absolute.clone()), configured), absolute.join(".makepad"),
            "an absolute test home must contain the app's .makepad directory",
        );
    }
}
