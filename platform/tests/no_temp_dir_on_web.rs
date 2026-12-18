//! Gate: production code the web build links never calls `std::env::temp_dir()`.
//!
//! Why: on `wasm32-unknown-unknown` std has no filesystem and `std::env::temp_dir()`
//! panics ("no filesystem on this platform"). On 18-12-2026 that panic killed every
//! web app built on this fork before its first frame: `live_annotate::live_edits_dir`
//! -> `screen_cap::repo_screencap_dir` -> `std::env::temp_dir()` (stack taken from
//! Chrome, Brasa's `brasa-web-spike`). The fix is `makepad_platform::home::temp_dir()`,
//! which returns a mere name on the web; this gate keeps the next caller from
//! reintroducing the panic, since a host `cargo test` can never see it happen.
//!
//! What it scans: `platform/src`, `draw/src`, `widgets/core/src` and every
//! `widgets/families/*/src` (what `makepad-widgets` links for wasm). Test code is
//! exempt: a line after the file's first `#[cfg(test)]` or `#[cfg(all(test, ...))]` does
//! not count (`cfg(any(test, ...))` is NOT test-only and does not stop the scan) (the repo puts
//! its test module last). Known limit: production code written *below* a test module
//! escapes the scan. Native-only files are listed in `NATIVE_ONLY` with their reason.
//!
//! Mutation (18-12-2026): putting `std::env::temp_dir()` back in
//! `widgets/core/src/screen_cap.rs::repo_screencap_dir` turns this test red naming
//! that line; same for `platform/src/log.rs::trace_log_dir`.

use std::path::{Path, PathBuf};

/// Files that never compile for the web, so `std::env::temp_dir()` is safe there.
const NATIVE_ONLY: &[(&str, &str)] = &[
    // `pub mod cx_native` is behind cfg(android|linux|macos|ios|tvos|windows) in os/mod.rs.
    ("platform/src/os/cx_native.rs", "native-only module"),
    // `pub mod prof_sampler` is behind cfg(all(not(relax), target_os = "macos")) in lib.rs.
    ("platform/src/prof_sampler.rs", "macOS-only module"),
    // The helper itself: its non-web branch is the one place that may call std.
    ("platform/src/home.rs", "the never-panicking helper"),
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// `(file, line number, line)` of every production `temp_dir()` call under `roots`.
fn offenders(repo: &Path, roots: &[PathBuf]) -> Vec<String> {
    let mut files = Vec::new();
    for root in roots {
        rust_files(root, &mut files);
    }
    let mut found = Vec::new();
    for file in files {
        let rel = file.strip_prefix(repo).unwrap_or(&file).to_string_lossy().replace('\\', "/");
        if NATIVE_ONLY.iter().any(|(path, _)| *path == rel) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        for (index, line) in text.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("#[cfg(test)]") || trimmed.starts_with("#[cfg(all(test,") {
                break;
            }
            let code = line.split("//").next().unwrap_or("");
            if code.contains("env::temp_dir") {
                found.push(format!("{rel}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn web_linked_production_code_never_calls_std_temp_dir() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("platform/ has a parent").to_path_buf();
    let mut roots = vec![repo.join("platform/src"), repo.join("draw/src"), repo.join("widgets/core/src")];
    if let Ok(families) = std::fs::read_dir(repo.join("widgets/families")) {
        roots.extend(families.flatten().map(|family| family.path().join("src")));
    }
    // The scan must see the file that panicked, or a moved tree turns this gate into a no-op.
    assert!(repo.join("widgets/core/src/screen_cap.rs").is_file(), "scan root moved: screen_cap.rs not found under {}", repo.display());
    let found = offenders(&repo, &roots);
    assert!(
        found.is_empty(),
        "std::env::temp_dir() panics on wasm32 (no filesystem); use makepad_platform::home::temp_dir():\n{}",
        found.join("\n")
    );
}

#[test]
fn the_scan_catches_a_planted_call_and_skips_test_code() {
    // The gate's own oracle: a planted offender is found, the same call under
    // #[cfg(test)] and in a comment is not.
    let dir = std::env::temp_dir().join(format!("no-temp-dir-on-web-{}", std::process::id()));
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("a.rs"),
        "// std::env::temp_dir() in a comment\nfn f() { let _ = std::env::temp_dir(); }\n#[cfg(test)]\nmod tests { fn g() { std::env::temp_dir(); } }\n",
    )
    .unwrap();
    let found = offenders(&dir, &[src]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(found, vec!["src/a.rs:2: fn f() { let _ = std::env::temp_dir(); }".to_string()]);
}
