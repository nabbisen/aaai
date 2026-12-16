use super::*;

fn rfc098_path_issue_diff() -> aaai::DiffEntry {
    aaai::DiffEntry {
        path: "linked".into(),
        diff_type: aaai::DiffType::Incomparable,
        is_dir: false,
        before_text: None,
        after_text: None,
        is_binary: false,
        before_size: None,
        after_size: None,
        before_sha256: None,
        after_sha256: None,
        stats: None,
        error_detail: Some("[AAAI-PATH-LINK] Link-like entries are not followed.".into()),
    }
}

#[test]
fn rfc098_initial_failure_is_actionable_without_replacing_prior_data() {
    let mut app = App {
        diffs: vec![rfc098_path_issue_diff()],
        is_loading: true,
        ..App::for_test()
    };
    let _ = app.update(Message::DiffFailed(
        "[AAAI-ROOT-UNAVAILABLE] Select a physical directory".into(),
    ));
    assert!(!app.is_loading);
    assert_eq!(app.diffs.len(), 1);
    let error = app
        .open_error
        .as_ref()
        .expect("root failure must be presented");
    assert!(error.message.contains("AAAI-ROOT-UNAVAILABLE"));
    assert!(!error.hint.is_empty());
}

#[test]
fn rfc098_rerun_failure_retains_prior_result_as_stale() {
    let mut app = App {
        diffs: vec![rfc098_path_issue_diff()],
        audit_dirty: true,
        is_loading: true,
        ..App::for_test()
    };
    let _ = app.update(Message::RerunDiffReady(Err(
        "[AAAI-ROOT-UNAVAILABLE] Select a physical directory".into(),
    )));
    assert!(!app.is_loading);
    assert!(
        app.audit_dirty,
        "a failed rerun must not mark stale data current"
    );
    assert_eq!(app.diffs.len(), 1);
    assert!(
        app.errors
            .iter()
            .any(|e| e.body.contains("AAAI-ROOT-UNAVAILABLE"))
    );
}

/// RFC 028 — verify the new `hint` field is populated when the
/// construction site passes `Some(...)`, alongside the existing
/// `field` and `message` fields.
#[test]
fn field_error_with_hint_holds_all_three_fields() {
    let fe = FieldError {
        field: "pattern".into(),
        message: "Pattern parse failed".into(),
        hint: Some("Test at regex101.com".into()),
    };
    assert_eq!(fe.field, "pattern");
    assert_eq!(fe.message, "Pattern parse failed");
    assert_eq!(fe.hint.as_deref(), Some("Test at regex101.com"));
}

/// RFC 028 — verify `hint: None` is a valid construction and
/// behaves identically to the pre-RFC-028 `FieldError` for
/// errors where a hint would just repeat the message
/// (e.g. "cannot be empty" validations).
#[test]
fn field_error_without_hint_remains_valid() {
    let fe = FieldError {
        field: "expected_content".into(),
        message: "Expected content cannot be empty.".into(),
        hint: None,
    };
    assert_eq!(fe.field, "expected_content");
    assert!(fe.hint.is_none());
}

// ── RFC 064 — suggest_patterns unit tests ────────────────────────

#[test]
fn rfc064_suggest_patterns_depth2() {
    let s = App::suggest_patterns("src/main.rs");
    assert!(
        s.contains(&"src/**".to_string()),
        "should suggest parent/**"
    );
    assert!(
        s.contains(&"**/*.rs".to_string()),
        "should suggest **/*.ext"
    );
}

#[test]
fn rfc064_suggest_patterns_depth3() {
    let s = App::suggest_patterns("node_modules/lodash/README.md");
    assert!(s.contains(&"node_modules/**".to_string()));
    assert!(s.contains(&"node_modules/**/*.md".to_string()));
    assert!(s.contains(&"**/*.md".to_string()));
    assert!(s.len() <= 3, "at most 3 suggestions");
}

#[test]
fn rfc064_suggest_patterns_no_extension() {
    let s = App::suggest_patterns("dist/output");
    // depth 2, no extension: only parent/**
    assert!(s.contains(&"dist/**".to_string()));
    assert!(
        !s.iter().any(|p| p.contains("**/*.")),
        "no ext-based chip when file has no extension"
    );
}

#[test]
fn rfc064_suggest_patterns_single_component() {
    let s = App::suggest_patterns("README.md");
    // single component (no /): no parent chip, only ext
    assert!(
        !s.iter().any(|p| p.contains("/**")),
        "no parent/** for single-component path"
    );
    assert!(s.contains(&"**/*.md".to_string()));
}

#[test]
fn rfc064_suggest_patterns_empty() {
    let s = App::suggest_patterns("");
    assert!(s.is_empty(), "empty path → no suggestions");
}

/// RFC 116 §S1.2, as RFC 115 §S2b D changed it: a toast goes by itself after its
/// reading time, and there is **no error toast** (an error is a standing notice;
/// see `an_error_is_a_notice_and_never_a_toast`). Since snora 0.70 (RFC-148) the
/// toast stack owns the clock and publishes each toast's `on_dismiss`, so what
/// is ours is the lifetime each kind gets, the message that removes a toast, and
/// that the message removes that toast and no other. snora's own suite tests the
/// clock.
#[test]
fn rfc116_toasts_go_by_themselves_and_dismiss_removes_one() {
    use snora::ToastLifetime;

    let mut app = App::for_test();
    app.push_toast(ToastKind::Info, "saved", "profile written");
    app.push_toast(ToastKind::Success, "done", "report exported");
    assert_eq!(app.toasts.len(), 2);

    for t in &app.toasts {
        assert!(
            matches!(t.lifetime, ToastLifetime::Transient(_)),
            "a {:?} toast must go by itself",
            t.intent
        );
        assert!(
            matches!(t.on_dismiss, Message::DismissToast(id) if id == t.id),
            "each toast publishes the message that removes it"
        );
    }

    let first_id = app.toasts[0].id;
    let publish = app.toasts[0].on_dismiss.clone();
    let _ = app.update(publish);
    assert_eq!(app.toasts.len(), 1);
    assert!(
        app.toasts.iter().all(|t| t.id != first_id),
        "the dismissed toast is gone"
    );
}

/// RFC 115 §S2b D, level 1: the two failures the handoff names end as notices
/// and the toast list stays empty.
#[test]
fn an_error_is_a_notice_and_never_a_toast() {
    // A failed re-run.
    let mut app = App {
        diffs: vec![rfc098_path_issue_diff()],
        is_loading: true,
        ..App::for_test()
    };
    let _ = app.update(Message::RerunDiffReady(Err("could not read".into())));
    assert_eq!(app.errors.len(), 1, "a failed re-run stands as a notice");
    assert!(app.errors[0].body.contains("could not read"));
    assert!(app.toasts.is_empty(), "no toast for an error");

    // A failed save: the folder cannot be written.
    let mut app = App::for_test();
    app.definition = Some(aaai::AuditDefinition::new_empty());
    app.definition_path = "/dev/null/audit.yaml".into();
    let _ = app.update(Message::SaveDefinition);
    assert_eq!(app.errors.len(), 1, "a failed save stands as a notice");
    assert!(app.toasts.is_empty(), "no toast for an error");
}

/// RFC 115 §S2b D, level 1: errors stack newest first, and dismissing one of
/// two removes that one only.
#[test]
fn dismissing_one_of_two_errors_removes_that_one_only() {
    let mut app = App::for_test();
    app.push_error("first", "one");
    app.push_error("second", "two");
    assert_eq!(
        app.errors
            .iter()
            .map(|e| e.title.as_str())
            .collect::<Vec<_>>(),
        ["second", "first"],
        "newest on top"
    );
    let older = app.errors[1].id;
    let newer = app.errors[0].id;
    let _ = app.update(Message::DismissError(older));
    assert_eq!(app.errors.len(), 1);
    assert_eq!(app.errors[0].id, newer, "the other error is still there");
}

/// RFC 116 §S2 — an OS switch recolours the app only when the choice is
/// `System`; a concrete choice is untouched. The theme is set explicitly,
/// not read from the maintainer's saved settings.
#[test]
fn rfc116_os_mode_changes_tokens_only_under_system_choice() {
    use iced::theme::Mode;

    let mut app = App {
        theme: AppTheme::System,
        os_mode: Mode::None,
        ..App::for_test()
    };
    app.refresh_design_tokens();
    let light = app.design_tokens.clone();

    let _ = app.update(Message::SystemThemeChanged(Mode::Dark));
    assert_eq!(app.os_mode, Mode::Dark);
    assert_ne!(app.design_tokens, light, "System + Dark must recolour");
    assert_eq!(
        app.design_tokens,
        crate::design_tokens::tokens_for(&AppTheme::Dark, Mode::None)
    );

    app.theme = AppTheme::Light;
    app.refresh_design_tokens();
    let fixed = app.design_tokens.clone();
    let _ = app.update(Message::SystemThemeChanged(Mode::Light));
    let _ = app.update(Message::SystemThemeChanged(Mode::Dark));
    assert_eq!(app.design_tokens, fixed, "a concrete choice ignores the OS");
}

/// RFC 106 Unit A — gate S1 (tests never touch the operator's real config).
/// `App::default()` is what the running application uses, and it reads the
/// saved settings; under `cfg(test)` that read is a tripwire. If this test
/// ever stops panicking, a test can silently depend on the operator's
/// `prefs.yaml` again.
#[test]
#[should_panic(expected = "operator's saved settings")]
fn app_default_cannot_read_the_operators_settings_in_a_test() {
    let _ = App::default();
}

// ── RFC 106 Unit B, B0b — gate S1, the write half ──────────────────────────
//
// Unit A stopped tests *reading* the operator's `prefs.yaml` and
// `profiles.yaml`. These hold the other half: under `cfg(test)` every settings
// write is recorded in `App::recorded_saves` instead of reaching the disk, and
// no code path can write them any other way.

/// Every path that writes a settings file, driven by its message. Each must be
/// recorded (so a harness can press *Save* and a test can see that it
/// happened) and none may reach the disk. The disk half is the `strace`
/// control in the Unit B report: zero writes to either file across the suite.
#[test]
fn every_settings_write_is_recorded_not_performed() {
    use super::SavedFile::{Prefs, Profiles};
    let _owner = crate::i18n::LOCALE_OWNER
        .lock()
        .unwrap_or_else(|e| e.into_inner());

    // A theme change saves prefs.
    let mut app = App::for_test();
    let _ = app.update(Message::SetTheme(AppTheme::Dark));
    assert_eq!(app.recorded_saves, [Prefs]);

    // Settings → Save saves prefs.
    let mut app = App::for_test();
    app.settings_draft = app.prefs.clone();
    let _ = app.update(Message::SaveSettings);
    assert_eq!(app.recorded_saves, [Prefs]);

    // Saving a named profile saves profiles, and reports success to its caller
    // (the "saved" toast, not the "couldn't write" one).
    let mut app = App::for_test();
    app.profile_name_input = "demo".into();
    let _ = app.update(Message::SaveProfile);
    assert_eq!(app.recorded_saves, [Profiles]);
    assert!(app.profile_name_input.is_empty(), "the save succeeded");

    // Deleting one saves profiles.
    let mut app = App::for_test();
    app.profile_name_input = "demo".into();
    let _ = app.update(Message::SaveProfile);
    let _ = app.update(Message::DeleteProfile(0));
    assert_eq!(app.recorded_saves, [Profiles, Profiles]);
    rust_i18n::set_locale("en");
}

/// The recording only protects the paths that go through it. A new
/// `.prefs.save()` or `.profiles.save()` anywhere in the GUI would write the
/// operator's real file from a test again, and nothing would say so. This
/// fails first, naming the file and line.
#[test]
fn only_the_recording_choke_point_calls_the_real_save() {
    fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).expect("read src") {
            let p = e.expect("entry").path();
            if p.is_dir() {
                rs_files(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rs_files(&src, &mut files);
    let mut offenders = Vec::new();
    for f in files {
        // The choke point itself, and this very file (it names the pattern).
        let name = f
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if name == "app.rs" || name == "app/tests.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&f).expect("read");
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if code.contains("prefs.save(")
                || code.contains("profiles.save(")
                || code.contains("profiles.touch(")
            {
                offenders.push(format!("{name}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "settings must be written only through App::persist_prefs / persist_profiles / \
         touch_profile, so a test records the write instead of performing it:\n{}",
        offenders.join("\n")
    );
}

// ── RFC 106 Unit B, B2 — selects are open when the app says so ─────────────

#[test]
fn a_select_opens_and_closes_when_asked_and_only_one_is_open() {
    use super::SelectId::{InspectorTemplate, SettingsLanguage, SettingsTheme};
    let mut app = App::for_test();
    let _ = app.update(Message::SelectOpenChanged(SettingsTheme, true));
    assert_eq!(app.open_select, Some(SettingsTheme));
    // Opening another replaces it: at most one dropdown is open.
    let _ = app.update(Message::SelectOpenChanged(SettingsLanguage, true));
    assert_eq!(app.open_select, Some(SettingsLanguage));
    // A late "close" for a select that is no longer the open one changes nothing.
    let _ = app.update(Message::SelectOpenChanged(InspectorTemplate, false));
    assert_eq!(app.open_select, Some(SettingsLanguage));
    // Escape on the open one closes it.
    let _ = app.update(Message::SelectOpenChanged(SettingsLanguage, false));
    assert_eq!(app.open_select, None);
}

#[test]
fn choosing_in_a_dropdown_or_leaving_its_screen_closes_it() {
    use super::SelectId::SettingsTheme;
    let _owner = crate::i18n::LOCALE_OWNER
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    for closing in [
        Message::SettingsThemeChanged(AppTheme::Dark),
        Message::SettingsLanguageChanged("en".into()),
        Message::CloseSettings,
        Message::SaveSettings,
        Message::SelectEntry(0),
    ] {
        let mut app = App::for_test();
        app.settings_draft = app.prefs.clone();
        let _ = app.update(Message::SelectOpenChanged(SettingsTheme, true));
        let label = format!("{closing:?}");
        let _ = app.update(closing);
        assert_eq!(app.open_select, None, "{label} should close the dropdown");
    }
    rust_i18n::set_locale("en");
}

/// Loading a recent project stamps its `last_used_at`, which `ProfileStore`
/// writes to the operator's real `profiles.yaml`. A test that presses *Open*
/// must record that, not do it (found by `strace` on the keyboard check).
#[test]
fn loading_a_profile_records_the_stamp_instead_of_writing_it() {
    use aaai::profile::store::{AuditProfile, ProfileStore};
    let _owner = crate::i18n::LOCALE_OWNER
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let profile = AuditProfile {
        name: "p".into(),
        before: "/nonexistent/before".into(),
        after: "/nonexistent/after".into(),
        definition: None,
        ignore_file: None,
        last_used_at: None,
    };
    let mut app = App::with_state(
        aaai::profile::prefs::UserPrefs::default(),
        ProfileStore {
            profiles: vec![profile],
        },
    );
    let _ = app.update(Message::LoadProfile(0));
    assert!(
        app.recorded_saves.contains(&SavedFile::Profiles),
        "the stamp was not recorded: {:?}",
        app.recorded_saves
    );
    rust_i18n::set_locale("en");
}
