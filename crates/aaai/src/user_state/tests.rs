use std::cell::Cell;
use std::ffi::OsString;
use std::path::PathBuf;

use super::UserStatePaths;

fn counted_default<'a>(
    calls: &'a Cell<usize>,
    path: PathBuf,
) -> impl FnOnce() -> Option<PathBuf> + 'a {
    move || {
        calls.set(calls.get() + 1);
        Some(path)
    }
}

#[test]
fn absent_override_uses_default_once() {
    let calls = Cell::new(0);
    let base = std::env::temp_dir().join("aaai-default-config");
    let paths = UserStatePaths::resolve_from(None, counted_default(&calls, base.clone())).unwrap();

    assert_eq!(calls.get(), 1);
    assert_eq!(paths.root(), base.join("aaai"));
}

#[test]
fn absolute_override_skips_default() {
    let calls = Cell::new(0);
    let root = std::env::temp_dir().join("aaai-override");
    let paths = UserStatePaths::resolve_from(
        Some(root.clone().into_os_string()),
        counted_default(&calls, PathBuf::from("unused")),
    )
    .unwrap();

    assert_eq!(calls.get(), 0);
    assert_eq!(paths.root(), root);
}

#[test]
fn empty_override_fails_without_default() {
    let calls = Cell::new(0);
    let result = UserStatePaths::resolve_from(
        Some(OsString::new()),
        counted_default(&calls, PathBuf::from("unused")),
    );

    assert!(result.is_err());
    assert_eq!(calls.get(), 0);
}

#[test]
fn relative_override_fails_without_default() {
    let calls = Cell::new(0);
    let result = UserStatePaths::resolve_from(
        Some(OsString::from("relative/state")),
        counted_default(&calls, PathBuf::from("unused")),
    );

    assert!(result.is_err());
    assert_eq!(calls.get(), 0);
}

#[cfg(unix)]
#[test]
fn non_unicode_absolute_override_skips_default() {
    use std::os::unix::ffi::OsStringExt;

    let calls = Cell::new(0);
    let root = OsString::from_vec(b"/tmp/aaai-\xFF-state".to_vec());
    let paths = UserStatePaths::resolve_from(
        Some(root.clone()),
        counted_default(&calls, PathBuf::from("unused")),
    )
    .unwrap();

    assert_eq!(calls.get(), 0);
    assert_eq!(paths.root(), PathBuf::from(root));
}

#[cfg(unix)]
#[test]
fn non_unicode_relative_override_fails_without_default() {
    use std::os::unix::ffi::OsStringExt;

    let calls = Cell::new(0);
    let root = OsString::from_vec(b"relative-\xFF-state".to_vec());
    let result =
        UserStatePaths::resolve_from(Some(root), counted_default(&calls, PathBuf::from("unused")));

    assert!(result.is_err());
    assert_eq!(calls.get(), 0);
}

#[test]
fn resolving_paths_does_not_create_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("missing-state");
    let paths = UserStatePaths::from_root(&root).unwrap();

    assert_eq!(paths.history(), root.join("history.jsonl"));
    assert_eq!(paths.profiles(), root.join("profiles.yaml"));
    assert_eq!(paths.prefs(), root.join("prefs.yaml"));
    assert!(!root.exists());
}

#[test]
fn ensure_for_write_creates_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("state");
    let paths = UserStatePaths::from_root(&root).unwrap();

    paths.ensure_for_write().unwrap();

    assert!(root.is_dir());
}

// ── RFC 106 Unit B, B0c — the process-wide refusal ──────────────────────────

#[test]
fn a_declared_test_process_refuses_the_os_config_directory() {
    // The path is built with `join`, as the code under test builds it: the
    // separator is the platform's (`\` on Windows), so it is not spelled here.
    let named = PathBuf::from("profiles-would-be-here")
        .join("aaai")
        .display()
        .to_string();
    let caught = std::panic::catch_unwind(|| {
        super::refuse_if_declared(true, false, || {
            Some(PathBuf::from("profiles-would-be-here"))
        });
    })
    .expect_err("a declared test process must refuse");
    let message = caught
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| caught.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .expect("a string panic message");
    assert!(
        message.contains(&named),
        "the panic should name {named}, got: {message}"
    );
}

#[test]
fn the_refusal_stays_quiet_when_not_declared_or_when_overridden() {
    // Not declared: production, and every process that never called the switch.
    super::refuse_if_declared(false, false, || panic!("must not even look"));
    // Declared, but pointed at a scratch directory by AAAI_TEST_STATE_DIR.
    super::refuse_if_declared(true, true, || panic!("must not even look"));
}
