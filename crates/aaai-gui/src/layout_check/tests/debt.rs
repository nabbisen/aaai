//! The known-debt ratchet: which layout defects exist today, and the rule that
//! the list may only shrink. The same pattern as `target_size_check`.
//!
//! The list itself is `known_debt.txt`, next to this module's parent, because
//! it is data — a few hundred lines that a generator writes and a person
//! deletes from. This file holds the parser, the glob expansion and the
//! comparison; the comparison is a pure function so that each way it can fail
//! is shown failing in `tests` below, which the real data (a list that is, by
//! construction, in step) never could.

use super::probe::{Defect, Finding};
use std::collections::{BTreeMap, BTreeSet};

/// A finding in one cell: `(cell id, defect, label)`. A label that occurs more
/// than once in a cell with the same defect carries an ordinal from the second
/// on (`Pending`, `Pending #2`, …), in tree order.
pub(super) type Key = (String, Defect, String);

/// The keys of one cell's findings, ordinals assigned.
pub(super) fn keys(cell: &str, findings: &[Finding]) -> Vec<Key> {
    let mut seen: BTreeMap<(Defect, &str), usize> = BTreeMap::new();
    let mut out = Vec::new();
    for f in findings {
        let n = seen.entry((f.defect, f.label.as_str())).or_insert(0);
        *n += 1;
        let label = if *n == 1 {
            f.label.clone()
        } else {
            format!("{} #{}", f.label, n)
        };
        out.push((cell.to_string(), f.defect, label));
    }
    out
}

/// One line of `known_debt.txt`: `cell-glob | defect | label`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Row {
    /// Five `/`-separated segments — scene, language, theme, window, text size
    /// — each a literal or `*`.
    pub(super) cell: String,
    pub(super) defect: Defect,
    pub(super) label: String,
}

fn defect_from(name: &str) -> Option<Defect> {
    [
        Defect::Collapsed,
        Defect::Clipped,
        Defect::OutsideWindow,
        Defect::Unreachable,
    ]
    .into_iter()
    .find(|d| d.name() == name)
}

pub(super) fn parse(text: &str) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim_end();
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(3, " | ");
        let (Some(cell), Some(defect), Some(label)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err(format!(
                "line {}: expected `cell | defect | label`, got {line:?}",
                n + 1
            ));
        };
        if cell.split('/').count() != 5 {
            return Err(format!(
                "line {}: a cell has five `/`-separated parts, got {cell:?}",
                n + 1
            ));
        }
        let defect = defect_from(defect)
            .ok_or_else(|| format!("line {}: unknown defect {defect:?}", n + 1))?;
        rows.push(Row {
            cell: cell.into(),
            defect,
            label: label.into(),
        });
    }
    Ok(rows)
}

fn matches(glob: &str, cell: &str) -> bool {
    glob.split('/')
        .zip(cell.split('/'))
        .all(|(g, c)| g == "*" || g == c)
}

/// Every key the rows stand for, over `cells`. A row that matches no cell is
/// an error (it is stale or misspelt), as is a key two rows both give.
pub(super) fn expand(rows: &[Row], cells: &[String]) -> Result<BTreeSet<Key>, String> {
    let mut out = BTreeSet::new();
    for row in rows {
        let mut any = false;
        for cell in cells.iter().filter(|c| matches(&row.cell, c)) {
            any = true;
            let key = (cell.clone(), row.defect, row.label.clone());
            if !out.insert(key) {
                return Err(format!(
                    "known debt lists `{cell} | {} | {}` twice",
                    row.defect.name(),
                    row.label
                ));
            }
        }
        if !any {
            return Err(format!(
                "known-debt row `{} | {} | {}` matches no cell",
                row.cell,
                row.defect.name(),
                row.label
            ));
        }
    }
    Ok(out)
}

/// The shortest lines that stand for `keys`: a theme segment becomes `*` when
/// the same finding occurs under all of `themes`.
pub(super) fn compress(keys: &BTreeSet<Key>, themes: &[&str]) -> Vec<String> {
    let mut groups: BTreeMap<(String, Defect, String), BTreeSet<String>> = BTreeMap::new();
    for (cell, defect, label) in keys {
        let mut parts: Vec<&str> = cell.split('/').collect();
        let theme = parts[2].to_string();
        parts[2] = "*";
        groups
            .entry((parts.join("/"), *defect, label.clone()))
            .or_default()
            .insert(theme);
    }
    let mut lines = Vec::new();
    for ((cell, defect, label), found) in groups {
        if themes.iter().all(|t| found.contains(*t)) {
            lines.push(format!("{cell} | {} | {label}", defect.name()));
        } else {
            for theme in found {
                let mut parts: Vec<&str> = cell.split('/').collect();
                parts[2] = &theme;
                lines.push(format!("{} | {} | {label}", parts.join("/"), defect.name()));
            }
        }
    }
    lines
}

/// The ratchet. `found` is what the screens show; `listed` is what the debt
/// list allows. They must be equal:
///
/// * a finding not listed is **new** — fix the layout; the list is not a
///   place to put it;
/// * a listed finding that no longer occurs is **stale** — delete its line, so
///   the list can only shrink.
pub(super) fn ratchet(
    found: &BTreeSet<Key>,
    listed: &BTreeSet<Key>,
    themes: &[&str],
) -> Result<(), String> {
    let new: BTreeSet<Key> = found.difference(listed).cloned().collect();
    let stale: BTreeSet<Key> = listed.difference(found).cloned().collect();
    if new.is_empty() && stale.is_empty() {
        return Ok(());
    }
    let mut msg = String::from("the layout's known debt is out of step with the screens\n");
    let show = |set: &BTreeSet<Key>| -> String {
        let lines = compress(set, themes);
        let mut s: String = lines
            .iter()
            .take(30)
            .map(|l| format!("    {l}\n"))
            .collect();
        if lines.len() > 30 {
            s.push_str(&format!("    … and {} more lines\n", lines.len() - 30));
        }
        s
    };
    if !new.is_empty() {
        msg.push_str(&format!(
            "\nNEW — {} finding(s) not in the list. Fix the layout. The list only shrinks, \
             so a new defect is not added to it:\n{}",
            new.len(),
            show(&new)
        ));
    }
    if !stale.is_empty() {
        msg.push_str(&format!(
            "\nSTALE — {} listed finding(s) no longer occur. Delete them from known_debt.txt \
             (the list may only shrink):\n{}",
            stale.len(),
            show(&stale)
        ));
    }
    Err(msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    const THEMES: [&str; 4] = ["light", "dark", "hc-light", "hc-dark"];

    fn cells() -> Vec<String> {
        THEMES
            .iter()
            .map(|t| format!("opening/en/{t}/800x550/default"))
            .collect()
    }

    fn key(cell: &str, defect: Defect, label: &str) -> Key {
        (cell.into(), defect, label.into())
    }

    fn set(keys: &[Key]) -> BTreeSet<Key> {
        keys.iter().cloned().collect()
    }

    #[test]
    fn a_list_in_step_with_the_screens_passes() {
        let k = set(&[key(&cells()[0], Defect::Collapsed, "Open")]);
        assert!(ratchet(&k, &k, &THEMES).is_ok());
    }

    #[test]
    fn a_new_finding_fails_and_says_to_fix_the_layout() {
        let found = set(&[key(&cells()[0], Defect::Clipped, "Brand new")]);
        let err = ratchet(&found, &BTreeSet::new(), &THEMES).unwrap_err();
        assert!(err.contains("NEW") && err.contains("Brand new"), "{err}");
        assert!(err.contains("Fix the layout"), "{err}");
    }

    #[test]
    fn a_listed_finding_that_now_passes_fails_as_stale() {
        let listed = set(&[key(&cells()[0], Defect::Collapsed, "Open")]);
        let err = ratchet(&BTreeSet::new(), &listed, &THEMES).unwrap_err();
        assert!(err.contains("STALE") && err.contains("Open"), "{err}");
    }

    #[test]
    fn fixing_one_label_while_another_breaks_is_not_masked() {
        let a = key(&cells()[0], Defect::Collapsed, "Open");
        let b = key(&cells()[0], Defect::Collapsed, "×");
        let err = ratchet(&set(&[b]), &set(&[a]), &THEMES).unwrap_err();
        assert!(err.contains("NEW") && err.contains("STALE"), "{err}");
    }

    #[test]
    fn a_row_matching_no_cell_is_an_error() {
        let rows = parse("nowhere/en/*/800x550/default | collapsed | Open").unwrap();
        let err = expand(&rows, &cells()).unwrap_err();
        assert!(err.contains("matches no cell"), "{err}");
    }

    #[test]
    fn the_same_finding_twice_is_an_error() {
        let rows = parse(
            "opening/en/*/800x550/default | collapsed | Open\n\
             opening/en/light/800x550/default | collapsed | Open",
        )
        .unwrap();
        assert!(expand(&rows, &cells()).unwrap_err().contains("twice"));
    }

    #[test]
    fn a_star_stands_for_every_theme_and_a_name_for_one() {
        let rows = parse(
            "opening/en/*/800x550/default | collapsed | Open\n\
             opening/en/dark/800x550/default | clipped | Only dark",
        )
        .unwrap();
        let k = expand(&rows, &cells()).unwrap();
        assert_eq!(k.len(), 5);
        assert!(k.contains(&key(&cells()[1], Defect::Clipped, "Only dark")));
    }

    #[test]
    fn compress_then_parse_then_expand_is_the_identity() {
        let mut k = BTreeSet::new();
        for c in cells() {
            k.insert(key(&c, Defect::Collapsed, "Open"));
        }
        k.insert(key(&cells()[2], Defect::Clipped, "Only hc-light"));
        let lines = compress(&k, &THEMES);
        assert_eq!(lines.len(), 2, "{lines:?}");
        let back = expand(&parse(&lines.join("\n")).unwrap(), &cells()).unwrap();
        assert_eq!(back, k);
    }

    #[test]
    fn repeated_labels_in_one_cell_get_ordinals_in_tree_order() {
        let f = |l: &str| Finding {
            defect: Defect::Collapsed,
            label: l.into(),
        };
        let got: Vec<String> = keys("c", &[f("Pending"), f("0"), f("Pending"), f("Pending")])
            .into_iter()
            .map(|k| k.2)
            .collect();
        assert_eq!(got, ["Pending", "0", "Pending #2", "Pending #3"]);
    }

    #[test]
    fn malformed_lines_are_reported_with_their_number() {
        assert!(
            parse("a/b/c/d/e | collapsed")
                .unwrap_err()
                .contains("line 1")
        );
        assert!(parse("a/b | collapsed | x").unwrap_err().contains("five"));
        assert!(
            parse("a/b/c/d/e | bogus | x")
                .unwrap_err()
                .contains("bogus")
        );
    }
}
