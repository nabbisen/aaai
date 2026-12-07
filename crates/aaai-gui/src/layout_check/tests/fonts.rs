//! RFC 106 Unit A §A4 — the harness measures with the fonts it brings, and
//! with nothing else.
//!
//! The first design measured whatever the machine had, and failed loudly when
//! it had no Japanese font. A CI probe showed that is not enough: on macOS the
//! symbols in the file tree's rows (`▼ ⚠ ✓ ~ −`) fall back to a different font
//! with different widths, and a label that is borderline on one OS collapses on
//! another. The debt list would then record which machine ran it, not what the
//! layout does.
//!
//! So [`install_bundled_only`] removes **every system face** from the font
//! database `iced_test`'s renderer uses and loads the three subsets in
//! `../fonts/` (see its `README.md`) beside the Fira Sans and icon faces that
//! `iced` already holds as embedded bytes. Every OS then shapes the same glyphs.
//! What is measured is the *bundled* faces, not the user's; whether text reads
//! well in a real font is a level-3 question, answered by a capture.
//!
//! **The coverage guard.** With no system face left, a character with no glyph
//! would be measured as a missing-glyph box, silently. [`bundled_fonts`] shapes
//! every character the UI can draw — every non-ASCII character in both locale
//! files **and** in the string and character literals of
//! `crates/aaai-gui/src` — and fails, naming them, on any glyph id 0.

use iced_test::renderer::graphics::text::{cosmic_text as ct, font_system};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Once;

const EN_YAML: &str = include_str!("../../../locales/en.yaml");
const JA_YAML: &str = include_str!("../../../locales/ja.yaml");

/// The subsets. Test code only: `package.exclude` keeps `../fonts/` out of the
/// published crate, and `cargo package` does not compile `cfg(test)` code.
const BUNDLED: [&[u8]; 3] = [
    include_bytes!("../fonts/NotoSansCJKjp-Regular-subset.otf"),
    include_bytes!("../fonts/NotoSansSymbols2-Regular-subset.ttf"),
    include_bytes!("../fonts/NotoEmoji-Regular-subset.ttf"),
];

/// The family the simulator asks for first (`iced_test::Simulator`).
const SIMULATOR_FAMILY: &str = "Fira Sans";

/// Make the font database hold only embedded faces, once per process.
///
/// Embedded means a `Binary` source: the Fira Sans and icon faces `iced`
/// compiles in, and the three subsets loaded here. A system face is a `File`
/// source. Runs before the first screen is laid out.
pub(super) fn install_bundled_only() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // snora 0.69 loads its own marks font (the select's chevron, the tick,
        // the cross) into the process-wide font system **the first time a
        // select is built**, which is mid-test and in whatever order the tests
        // run. A late load changes how text shapes for every screen laid out
        // after it, so the same screen measured differently depending on which
        // test ran first. Build one now so the font is in before anything is
        // laid out, and the harness is the same in any order (RFC 106 Unit C).
        let tokens = snora::design::Tokens::light();
        let _preload: iced::Element<'_, ()> = snora::design::select(
            &tokens,
            vec!["x".to_string()],
            None,
            |_: String| (),
            snora::LayoutDirection::Ltr,
        )
        .into();
        let mut guard = font_system().write().expect("font system lock");
        let system: Vec<_> = guard
            .raw()
            .db()
            .faces()
            .filter(|f| !matches!(f.source, ct::fontdb::Source::Binary(_)))
            .map(|f| f.id)
            .collect();
        for id in system {
            guard.raw().db_mut().remove_face(id);
        }
        for bytes in BUNDLED {
            guard.load_font(Cow::Borrowed(bytes));
        }
        let left = guard
            .raw()
            .db()
            .faces()
            .filter(|f| !matches!(f.source, ct::fontdb::Source::Binary(_)))
            .count();
        assert_eq!(left, 0, "a system font survived the purge");
    });
}

// ── Which characters the UI can draw ─────────────────────────────────────

/// The characters of a source file that its string and character literals can
/// put on screen: the non-ASCII ones, with `\u{…}` escapes decoded.
///
/// A small scanner, not a Rust parser: it skips `//` and `/* */` comments,
/// reads `"…"` with escapes and `'x'` / `'\u{…}'` character literals, and
/// leaves lifetimes alone. It does not read raw strings (`r#"…"#`); the GUI
/// source has none, and `no_raw_strings_hide_from_the_scan` keeps it so.
pub(super) fn literal_characters(src: &str) -> BTreeSet<char> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = BTreeSet::new();
    let mut i = 0;
    let note = |c: char, out: &mut BTreeSet<char>| {
        if !c.is_ascii() {
            out.insert(c);
        }
    };
    // Decodes an escape whose backslash is at `chars[i]`; returns the next index.
    fn escape(chars: &[char], i: usize) -> (Option<char>, usize) {
        match chars.get(i + 1) {
            Some('u') if chars.get(i + 2) == Some(&'{') => {
                let mut j = i + 3;
                let mut hex = String::new();
                while let Some(&c) = chars.get(j) {
                    j += 1;
                    if c == '}' {
                        break;
                    }
                    hex.push(c);
                }
                (
                    u32::from_str_radix(&hex.replace('_', ""), 16)
                        .ok()
                        .and_then(char::from_u32),
                    j,
                )
            }
            Some(_) => (None, i + 2),
            None => (None, i + 1),
        }
    }
    while i < chars.len() {
        match chars[i] {
            '/' if chars.get(i + 1) == Some(&'/') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '/' if chars.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
            }
            '"' => {
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' {
                        let (decoded, next) = escape(&chars, i);
                        if let Some(c) = decoded {
                            note(c, &mut out);
                        }
                        i = next;
                    } else {
                        note(chars[i], &mut out);
                        i += 1;
                    }
                }
                i += 1;
            }
            '\'' => {
                // A character literal, or a lifetime (`'a`), which has no
                // closing quote one character on.
                if chars.get(i + 1) == Some(&'\\') {
                    let (decoded, next) = escape(&chars, i + 1);
                    if let Some(c) = decoded {
                        note(c, &mut out);
                    }
                    i = next;
                } else if chars.get(i + 2) == Some(&'\'') {
                    note(chars[i + 1], &mut out);
                    i += 3;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out
}

fn source_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()))
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            source_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every non-ASCII character the UI can draw: both locale files, and the
/// literals of every Rust source file under `crates/aaai-gui/src`.
pub(super) fn needed_characters() -> BTreeSet<char> {
    let mut all: BTreeSet<char> = EN_YAML
        .chars()
        .chain(JA_YAML.chars())
        .filter(|c| !c.is_ascii())
        .collect();
    let mut files = Vec::new();
    source_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 20, "found only {} source files", files.len());
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        all.extend(literal_characters(&text));
    }
    all
}

// ── Shaping ──────────────────────────────────────────────────────────────

/// The characters of `chars` no face in the database can draw, and the
/// families that drew the rest.
fn shape(chars: &[char]) -> (BTreeSet<char>, BTreeSet<String>) {
    install_bundled_only();
    // One character per word, so no run spans two of them.
    let text: String = chars.iter().flat_map(|c| [*c, ' ']).collect();

    let mut guard = font_system().write().expect("font system lock");
    let fs = guard.raw();
    let mut buffer = ct::Buffer::new(fs, ct::Metrics::new(14.0, 20.0));
    buffer.set_size(fs, Some(100_000.0), None);
    let attrs = ct::Attrs::new().family(ct::Family::Name(SIMULATOR_FAMILY));
    buffer.set_text(fs, &text, &attrs, ct::Shaping::Advanced, None);
    buffer.shape_until_scroll(fs, false);

    let mut missing = BTreeSet::new();
    let mut families = BTreeSet::new();
    for run in buffer.layout_runs() {
        for g in run.glyphs {
            let Some(c) = run.text[g.start..g.end].chars().next() else {
                continue;
            };
            if c == ' ' {
                continue;
            }
            if g.glyph_id == 0 {
                missing.insert(c);
            } else if let Some(face) = fs.db().face(g.font_id)
                && let Some((name, _)) = face.families.first()
            {
                families.insert(name.clone());
            }
        }
    }
    (missing, families)
}

/// Characters of `chars` that no bundled face can draw.
pub(super) fn missing_in(chars: &[char]) -> BTreeSet<char> {
    shape(chars).0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BundledFonts {
    /// How many distinct non-ASCII characters were shaped.
    pub(super) characters: usize,
    /// Families that supplied at least one of them, sorted.
    pub(super) families: Vec<String>,
}

/// Prove every character the UI can draw has a glyph in the bundled faces;
/// `Err` names the ones that do not and what to do about it.
pub(super) fn bundled_fonts() -> Result<BundledFonts, String> {
    let chars: Vec<char> = needed_characters().into_iter().collect();
    assert!(
        chars.len() > 100,
        "only {} non-ASCII characters found — are the locale files and sources read?",
        chars.len()
    );
    let (missing, families) = shape(&chars);
    if !missing.is_empty() {
        let shown: String = missing.iter().take(24).collect();
        let codes: Vec<String> = missing
            .iter()
            .take(24)
            .map(|c| format!("U+{:04X}", *c as u32))
            .collect();
        return Err(format!(
            "no bundled face can draw {} of the {} non-ASCII characters the UI can show: {shown} ({}). \
             Without a glyph they would be measured as missing-glyph boxes. Add each to the right file in \
             crates/aaai-gui/src/layout_check/fonts/chars/ and subset again, as that directory's README.md \
             says — or, if the character should not be there, remove it from the string.",
            missing.len(),
            chars.len(),
            codes.join(" "),
        ));
    }
    Ok(BundledFonts {
        characters: chars.len(),
        families: families.into_iter().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(s: &str) -> Vec<char> {
        literal_characters(s).into_iter().collect()
    }

    #[test]
    fn string_and_char_literals_are_read_and_comments_are_not() {
        let src = "let a = \"日本\"; let b = '▸'; // ⚠ in a comment\n/* ✕ here */ let c = \"x\";";
        assert_eq!(lit(src), vec!['▸', '日', '本']);
    }

    #[test]
    fn unicode_escapes_are_decoded() {
        let src = r#"let a = "\u{26A0} and \u{1F50D}"; let b = '\u{2713}';"#;
        assert_eq!(lit(src), vec!['⚠', '✓', '🔍']);
    }

    #[test]
    fn a_lifetime_is_not_a_character_literal() {
        let src = "fn f<'a>(x: &'a str) -> &'a str { \"é\" }";
        assert_eq!(lit(src), vec!['é']);
    }

    #[test]
    fn an_escaped_quote_does_not_end_the_string() {
        assert_eq!(lit(r#"let s = "a\"→b";"#), vec!['→']);
    }

    /// The scanner reads no raw strings. A raw string with only ASCII in it
    /// hides nothing; one with a symbol in it would escape the guard, so fail
    /// here, loudly, rather than silently there.
    #[test]
    fn no_raw_string_hides_a_non_ascii_character_from_the_scan() {
        let mut files = Vec::new();
        source_files(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut files,
        );
        for f in files {
            // This file's own test text spells the pattern out.
            if f.ends_with("layout_check/tests/fonts.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&f).unwrap();
            for (open, close) in [("r#\"", "\"#"), ("r\"", "\"")] {
                let mut from = 0;
                while let Some(at) = text[from..].find(open) {
                    let start = from + at;
                    let body = start + open.len();
                    from = body;
                    // `br"`, `for"` and the like are not raw strings.
                    let before = text[..start].chars().next_back();
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let end = text[body..].find(close).map_or(text.len(), |e| body + e);
                    assert!(
                        text[body..end].is_ascii(),
                        "{} has a raw string with non-ASCII text in it",
                        f.display()
                    );
                    from = end;
                }
            }
        }
    }

    /// The guard is a real check: a character no bundled face has is reported.
    /// Built at run time so that this file itself never names it.
    #[test]
    fn a_character_no_bundled_face_has_is_reported_missing() {
        let runic = char::from_u32(0x16A0).unwrap();
        let private = char::from_u32(0x10FFFD).unwrap();
        let got = missing_in(&[runic, private, 'a', '日']);
        assert!(got.contains(&runic) && got.contains(&private));
        assert!(!got.contains(&'a') && !got.contains(&'日'));
    }

    #[test]
    fn a_missing_character_makes_the_guard_fail_with_its_code_point() {
        // Simulate a source file that draws a character no face has.
        let runic = char::from_u32(0x16A0).unwrap();
        let src = format!("let s = \"{runic}\";");
        let needed = literal_characters(&src);
        assert!(needed.contains(&runic));
        assert!(missing_in(&needed.into_iter().collect::<Vec<_>>()).contains(&runic));
    }

    #[test]
    fn only_bundled_faces_remain_after_the_purge() {
        // Shape something from each bundled face and ask who answered.
        let (_, families) = shape(&['日', '▸', '📁', 'a']);
        for f in &families {
            assert!(
                [
                    "Fira Sans",
                    "Noto Sans CJK JP",
                    "Noto Sans Symbols 2",
                    "Noto Emoji"
                ]
                .contains(&f.as_str()),
                "a face outside the bundle answered: {f}"
            );
        }
        assert!(families.len() >= 3, "{families:?}");
    }

    #[test]
    fn every_character_the_ui_can_draw_has_a_glyph() {
        let found = bundled_fonts().unwrap_or_else(|e| panic!("{e}"));
        assert!(found.characters > 300, "{found:?}");
    }
}
