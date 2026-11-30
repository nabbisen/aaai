//! RFC 106 Unit A §A4 — Japanese must be measured with Japanese glyphs.
//!
//! aaai bundles no fonts; the simulator draws Latin text in the Fira Sans that
//! `iced_test` brings, and falls back to *the machine's* fonts for anything
//! else. With no CJK font installed, Japanese is shaped to missing-glyph boxes
//! of a different width, and every `ja` cell would pass or fail on numbers
//! that mean nothing. So the harness first proves that every Japanese
//! character aaai ships has a real glyph, and fails loudly if not.
//!
//! **How coverage is decided.** The characters are read from the shipped
//! `locales/ja.yaml` (hiragana, katakana, ideographs, full-width forms —
//! `U+3000..=U+30FF`, `U+3400..=U+9FFF`, `U+FF00..=U+FFEF`), so a new string
//! is covered without touching this file. They are shaped by the *same*
//! `cosmic-text` font system the simulator's renderer uses, with the same
//! first-choice family, and a glyph id of `0` (`.notdef`, the missing-glyph
//! box) means "no font had it". The family that supplied each glyph is
//! recorded, so the log says which font the machine resolved.

use iced_test::renderer::graphics::text::{cosmic_text as ct, font_system};
use std::collections::BTreeSet;

const JA_YAML: &str = include_str!("../../../locales/ja.yaml");

/// The family the simulator asks for first (`iced_test::Simulator`).
const SIMULATOR_FAMILY: &str = "Fira Sans";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct JapaneseFonts {
    /// How many distinct Japanese characters were shaped.
    pub(super) characters: usize,
    /// Families that supplied at least one of them, sorted.
    pub(super) families: Vec<String>,
}

fn is_japanese(c: char) -> bool {
    matches!(c as u32,
        0x3000..=0x30FF | 0x3400..=0x9FFF | 0xFF00..=0xFFEF)
}

/// The distinct Japanese characters of `yaml`, in code-point order.
pub(super) fn japanese_characters(yaml: &str) -> Vec<char> {
    let set: BTreeSet<char> = yaml.chars().filter(|c| is_japanese(*c)).collect();
    set.into_iter().collect()
}

/// The characters among `chars` that no font on this machine can draw,
/// and (for the log) the families that drew the rest.
fn shape(chars: &[char]) -> (BTreeSet<char>, BTreeSet<String>) {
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

/// Characters of `chars` that no installed font can draw.
pub(super) fn missing_in(chars: &[char]) -> BTreeSet<char> {
    shape(chars).0
}

/// Shape every Japanese character aaai ships; `Err` names the ones no font
/// on this machine can draw.
pub(super) fn japanese_fonts() -> Result<JapaneseFonts, String> {
    let chars = japanese_characters(JA_YAML);
    assert!(
        chars.len() > 50,
        "locales/ja.yaml yielded only {} Japanese characters — is the file read correctly?",
        chars.len()
    );
    let (missing, families) = shape(&chars);
    if !missing.is_empty() {
        let shown: String = missing.iter().take(24).collect();
        return Err(format!(
            "no installed font can draw {} of the {} Japanese characters aaai ships (e.g. {shown}). \
             The `ja` layout cells would measure missing-glyph boxes, which means nothing. \
             Install a CJK font — on Debian/Ubuntu `fonts-noto-cjk`, on Fedora `google-noto-sans-cjk-fonts`, \
             on Arch `noto-fonts-cjk` — and run again.",
            missing.len(),
            chars.len(),
        ));
    }
    Ok(JapaneseFonts {
        characters: chars.len(),
        families: families.into_iter().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_japanese_characters_are_picked_out_of_a_mixed_string() {
        let got = japanese_characters("abc 設定 ひらがな カタカナ ！ ▸ 1");
        assert!(got.contains(&'設') && got.contains(&'ひ') && got.contains(&'カ'));
        assert!(got.contains(&'！'), "full-width forms count");
        assert!(!got.contains(&'a') && !got.contains(&'▸') && !got.contains(&'1'));
    }

    #[test]
    fn characters_come_back_sorted_and_unique() {
        assert_eq!(japanese_characters("ああ設あ設"), vec!['あ', '設']);
    }
}
