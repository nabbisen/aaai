# Fonts for the layout harness (RFC 106 Unit A)

The headless layout harness (`../tests/fonts.rs`) measures text with **these faces
and nothing else**: it removes every system face from the font database before it
renders a screen. Latin is Fira Sans, which `iced_test` brings; the three files here
cover everything else the UI can draw. Layout therefore does not depend on which
machine runs it. They are loaded only by test code, are **not** part of the
published crate (`aaai-gui/Cargo.toml`, `package.exclude`), and are never used by the
application, which draws with the user's own fonts.

| File | Subset of | Licence file | Reserved Font Name |
|---|---|---|---|
| `NotoSansCJKjp-Regular-subset.otf` | Noto Sans CJK JP Regular, v2.004 (Adobe / Google) | `OFL-NotoSansCJK.txt` | none declared |
| `NotoSansSymbols2-Regular-subset.ttf` | Noto Sans Symbols 2, v2.008 (The Noto Project Authors) | `OFL-NotoSansSymbols2.txt` | none declared |
| `NotoEmoji-Regular-subset.ttf` | Noto Emoji (monochrome), v3.002, weight 400 instance (Google) | `OFL-NotoEmoji.txt` | none declared |

**Reserved Font Name.** Each OFL text above was read for a Reserved Font Name
clause: each contains the licence's *definition* of the term and **no name listed
under it**, and the copyright strings inside the fonts (`name` ids 0 and 13) list
none either. A subset is a Modified Version, so these files say so here; they keep
their original family names, which the OFL permits when none is reserved. If an
upstream release ever declares one, rename the subset.

**These are subsets**, modified from the originals only by removing glyphs (and,
for the emoji, fixing the variable `wght` axis at 400). No outline was edited.

## Which character comes from which file

Fira Sans is asked first, so it supplies whatever it has. For the rest:

- `chars/chars-cjk.txt` — every Japanese character in `locales/*.yaml` and in the
  string literals of `crates/aaai-gui/src`, plus the symbols this face also has
  (`§ · × — … ← ↑ → ↓ − ① ② ③ ─ ▶ ▼ ○ ● ⚠ ✓`);
- `chars/chars-sym2.txt` — `▸ ▾ ✕ ✗`;
- `chars/chars-emoji.txt` — `ℹ ↩ ⚙ 💡 📁 🔍` (monochrome, so a few KB, not the
  colour face's megabytes: layout needs only advance widths).

## Inputs (so the subsets can be redone)

| Input | SHA-256 | Where it came from |
|---|---|---|
| `NotoSansCJK-Regular.ttc` (face 0 = JP) | `b76b0433203017ca80401b2ee0dd69350349871c4b19d504c34dbdd80541690a` | Arch package `noto-fonts-cjk` 20240730-1 (upstream: github.com/notofonts/noto-cjk) |
| `NotoSansSymbols2-Regular.ttf` | `c4a0a80f0041ce4be81e2478faad22776d23edb98ae3f0d19bd37044820ecf9d` | Arch package `noto-fonts` 1:2026.11.01-1 (upstream: github.com/notofonts/symbols) |
| `NotoEmoji[wght].ttf` | `de6c18832938afc99caf132b39d6a30a19bac7f2e812e28db2535b4608d27551` | github.com/google/fonts, `ofl/notoemoji/`, fetched 2026-11-30 |

## Redoing them

When the guard in `tests/fonts.rs` says a character has no glyph, add it to the
right `chars/` file and run (fontTools):

```
pyftsubset NotoSansCJK-Regular.ttc --font-number=0 --text-file=chars/chars-cjk.txt \
  --layout-features= --no-hinting --desubroutinize \
  --output-file=NotoSansCJKjp-Regular-subset.otf
pyftsubset NotoSansSymbols2-Regular.ttf --text-file=chars/chars-sym2.txt \
  --layout-features= --no-hinting --output-file=NotoSansSymbols2-Regular-subset.ttf
python3 -c "from fontTools.ttLib import TTFont; from fontTools.varLib import instancer; \
  instancer.instantiateVariableFont(TTFont('NotoEmoji[wght].ttf'), {'wght': 400}).save('NotoEmoji-static.ttf')"
pyftsubset NotoEmoji-static.ttf --text-file=chars/chars-emoji.txt \
  --layout-features= --no-hinting --output-file=NotoEmoji-Regular-subset.ttf
```

Then regenerate `../known_debt.txt` only if the guard and review say the layout
changed — a font change must not move the debt list by itself.
