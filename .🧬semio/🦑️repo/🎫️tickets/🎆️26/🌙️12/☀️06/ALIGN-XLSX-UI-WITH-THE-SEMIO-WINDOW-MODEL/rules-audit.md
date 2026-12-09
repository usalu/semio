# Rules Audit: ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL

Read-only audit of 2026-12-08 against `/Users/ueli/Documents/semio/CLAUDE.md`. No code was edited, no build was run. All paths below are relative to the repo root `/Users/ueli/Documents/semio`.

## Scope

- Source: `git status --short` and `git diff --name-only`, filtered to the five path scopes, then limited by file mtime to 2026-12-06 to 2026-12-08 (406 files), then intersected with the files named in this ticket's reports (`*.md` in this folder). Result: 176 files (142 `.rs`, 8 `.tsx`, 5 `.ts`, 6 `.toml`, 12 `.json`, 3 `.py`).
- Of the 176 files, the git diff (unstaged) set is a subset. Most files are staged (`R`/`A`/`M` in the index), so the staged state was used.

## Summary

| Rule | Result | Findings |
|---|---|---|
| 1. Strings with both English and German, no default language | Violations | 1 implicit English default; about 20 English-only fault or error messages (about 60 more `Unknown body` faults, Appendix B); 1 inline bilingual group that bypasses the catalog (advisory) |
| 2. Docstrings start with an emoji | Pass | 0 |
| 3. No comments inside bodies | Violations | 2 plain `//` comments in a fn body; 73 `//#region` markers inside impl/component bodies; 49 `// 🚫️async` notes between doc comments and items (advisory) |
| 4. Leftover debug output | Violations | 6 in the named set; 2 out-of-named-set items in in-scope paths; `[stallprobe]` listed separately |
| 5. Path length above 256 chars | Pass | max 209 chars (absolute) |
| 6. New runtime external dependencies | 1 violation | `serde_json` imported at runtime in one new location; no new external crate in any manifest |

## Findings

### Rule 1: Strings without both English and German, or with a default language

Violations:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs`:169-170: `let text = if german { "Wählen Sie zuerst einen Zellbereich aus." } else { "Select a cell range first." };`. Every non-German locale gets English, so English is an assumed default.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/✅️valid/✏️editor/🦀️.rs`:299 and :301, and `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs`:293 and :295: English-only fault messages ("The XML document has no root node to edit.", "The addressed XML node is not a text node.").
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs`:544: "Choose a range of vacant, unmerged cells outside any existing array." has no German.
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`:136, :138, :201, :204, :207: English-only fault messages ("Source budget absent", "Source scope budget absent", "Source scope loan absent").
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs`:312, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs`:313, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs`:315: "Stdio media source requires its exact published output port" has no German.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs`:136: "Frame range {start}-{end} must satisfy 0 <= start < end <= {}" has no German.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs`:339, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs`:333, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs`:150: "The … document changed before this … draft was applied." has no German.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs`:115 and :140: "Template application payload is missing" and "Template applications require their retained native tool job" have no German.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/✏️editor/🦀️.rs`:173: "The byte editor contains an odd digit count or a non-hexadecimal digit." has no German.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/✏️editor/🦀️.rs`:180: "The compression summary must contain valid method, windowBits, levelHint, and presetDictionary field…" has no German.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx`:254: `throw new Error("Input command target changed")` has no German. Probably internal, but check whether it reaches the UI.
- About 60 `"Unknown body: {body_key}"` / `"Unknown body: {body}"` faults in the xlsx, artifact codec, and `🦀️.rs` files have no German. Probably internal. Full list in Appendix B.

Advisory (passes the rule, but does not use the translation catalog):

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx`:230-234 and :827-829: English and German are hard-coded in ternaries on `i18n.resolvedLanguage`, and the value becomes `undefined` or `null` for any other language. Consider moving these into the translation resources.

Passing checks: Rust labels use `LocalizedLabel::native(en, de)` (for example `window-kit/🦀️.rs:144-186`, `workbook.rs:14-37`), and most fault and label pairs are bilingual on the same line. The Tree component (`🌳️Tree/`) has no user-visible strings. The JSON files in the set are test fixtures only.

### Rule 2: Docstrings start with an emoji

Pass. The first line of every `///`, `//!`, `/**`, and Python `"""` block in the 176 files starts with an emoji. 0 violations.

### Rule 3: No comments inside function or definition bodies

Violations (inside a function body):

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`:46-47: two `//` lines inside the body of `bind_window_posting`.

Violations (region markers inside impl or component bodies):

- 73 `//#region` / `//#endregion` markers, listed in Appendix A. Examples: `🖌️Paint2dHost/🟦️.tsx:320`, `:423`, `:425`, `:452`, and the `🎨️svg`, `🧿️semio`, and `📕️xlsx` codec `🦀️.rs` files. The depth estimate is a brace count, so some markers may sit at module level. Check each one before fixing.

Advisory (outside function bodies, but between a doc comment and its item):

- 49 `// 🚫️async: E1 …` notes before `pub fn` items, listed in Appendix A. Two sit inside a `mod` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/🚪️io/🧪️tests/🔬️unit/🦀️.rs`:94 and :105. Decide the whole group together.

### Rule 4: Leftover debug output

Violations in the named set:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs`:93: `eprintln!("[shell-effect] …")` in a test harness.
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs`:47: `eprintln!("[TRACE] receiving exit=…")`.
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`:312 and :318: `eprintln!("[TRACE] receiving adaptive-work-zero …")`, gated by `runtime_diagnostics_enabled()`. Still debug output in production code.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`:163: `console.debug("[os-shell] …")`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`:81: `eprintln!("[TRACE] typed-operation slots …")`.

Not violations: `pdf/…/🦀️.rs:1267` and `Canvas2dHost/…/🦀️.rs:105` use `probe` as a variable name.

Out of the named set, in the audited path scopes (not checked against the ticket reports):

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs`:184: `eprintln!("[TRACE] maintenance …")`.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🧩️composition/🔗️conversions/📜️script.ts`:11: `console.log(...)`.

#### `[stallprobe]` probes (added by another agent, listed separately)

None in the audited files. Found elsewhere in the repo, outside the named set:

- `🧰️framework/🔨️modules/🏪️store/⚙️engine/🧳️bundle/🦀️.rs`:103: `eprintln!("[stallprobe] store phase=…")`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump/🦀️.rs`:290 and :329: `eprintln!("[stallprobe] pre op=…")` and `eprintln!("[stallprobe] op=…")`.

`[intentprobe]` and `[lanedbg` do not occur in the repo.

### Rule 5: File paths longer than 256 characters

Pass. The longest audited path is 209 characters (absolute, Unicode code points). The longest repo-relative path is 181 characters (UTF-16 units).

### Rule 6: New runtime dependencies on external libraries

Violation:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs`:14: `use serde_json::Value;`. HEAD has no `serde_json` reference in this file, so the runtime use is new. `serde_json` is a pre-existing workspace dependency (root `Cargo.toml:1234`), so the crate itself is not new. Replace it with an in-house value type behind an interface.

Pass for manifests:

- The only new manifest is `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🚪️io/📦️packages/🦀️rust/Cargo.toml`. Its dependencies are internal, plus `serde_json` (pre-existing workspace dependency).
- The external crates in the other manifests (`calamine`, `quick-xml`, `zip`, `blake3`, `geojson`, `serde_json`) are pre-existing in HEAD, or dev-only as the testing rule allows.

## Notes

- Runtime `serde_json` is already used in other pre-existing runtime files (for example `paint2d/🦀️.rs`, `clipboard/🦀️.rs`, `keyboard/🦀️.rs`). Those are not counted as new violations.
- Line numbers reflect the working tree at audit time. Other agents are editing these files, so re-check before fixing.

## Appendix A: in-body comment lines (Rule 3)

| Location | Kind | Text |
|---|---|---|
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:485` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:487` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:494` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:500` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:517` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:538` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:545` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:290` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:313` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:318` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:336` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:345` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:405` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:370` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:372` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:379` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:394` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:411` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:435` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:449` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:415` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:417` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:434` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:486` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:498` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:503` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:514` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:537` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:544` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/✏️editor/🦀️.rs:271` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/✏️editor/🦀️.rs:280` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:398` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:411` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:416` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:427` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:450` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:457` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs:412` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs:430` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs:435` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs:452` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs:512` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:709` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:711` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:728` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:790` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:793` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:798` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:815` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:875` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs:715` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs:717` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs:724` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs:730` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs:747` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/🚪️io/🧪️tests/🔬️unit/🦀️.rs:94` | async-note (item-level) | `// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/🚪️io/🧪️tests/🔬️unit/🦀️.rs:105` | async-note (item-level) | `// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:432` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:434` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:451` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:489` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:508` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:513` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:530` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:590` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:613` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:620` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:402` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:404` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:421` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:459` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:473` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:478` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:495` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:555` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:578` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:585` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:598` | region-marker | `//#region 🔖️ImperativeRegister` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:605` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:615` | region-marker | `//#endregion 🔖️ImperativeRegister` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:384` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:405` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:410` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:428` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:438` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:498` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:425` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:427` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:444` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:496` | region-marker | `//#region 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:508` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:513` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:524` | region-marker | `//#endregion 🔖️Declaration` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:547` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:554` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:649` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:651` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:657` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:669` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:686` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:709` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:716` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/✏️editor/🦀️.rs:355` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/✏️editor/🦀️.rs:363` | region-marker | `//#endregion 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:529` | region-marker | `//#region 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:531` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:537` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:549` | async-note (item-level) | `// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-boun` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:566` | region-marker | `//#endregion 🔖️ArtifactKind` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:589` | region-marker | `//#region 🔖️Dialect` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:596` | region-marker | `//#endregion 🔖️Dialect` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx:35` | region-marker | `//#endregion 📤️DocumentTransfer` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:320` | region-marker | `//#region Session lifecycle` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:423` | region-marker | `//#endregion Session lifecycle` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:425` | region-marker | `//#region CompositeViewportReporting` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:450` | region-marker | `//#endregion CompositeViewportReporting` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:452` | region-marker | `//#region PickInteraction` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:492` | region-marker | `//#endregion PickInteraction` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:494` | region-marker | `//#region Marquee` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:528` | region-marker | `//#endregion Marquee` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:530` | region-marker | `//#region Pointer` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx:772` | region-marker | `//#endregion Pointer` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs:46` | plain comment | `// Redeemed returns use their own reservation. The physical recipient records` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs:47` | plain comment | `// both payments, while the publication family reports only its own loan.` |

## Appendix B: English-only literal lines (Rule 1, unfiltered heuristic)

| Location | Text |
|---|---|
| `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs:462` | `Playback waits for a revision-bound document resource.` |
| `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs:538` | `Replaces the whole open document with one of the bundled examples for its format, by example id.` |
| `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs:539` | `Ersetzt das gesamte offene Dokument durch eines der mitgelieferten Beispiele für sein Format, anhand` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/✏️editor/🦀️.rs:267` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs:377` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/✏️editor/🦀️.rs:223` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🌐️iso21320/✏️editor/🦀️.rs:216` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:206` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs:260` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/9️⃣89a/🪆️subsets/🧱️base/✏️editor/🦀️.rs:260` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:164` | `The document changed before this cut was applied. / Das Dokument wurde vor dem Schnitt geändert.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:313` | `Stdio media source requires its exact published output port` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs:343` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔬️tiny/✏️editor/🦀️.rs:274` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🔰️basic/✏️editor/🦀️.rs:262` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🏅️standards/🔖️1.1/🪆️subsets/🧱️base/✏️editor/🦀️.rs:229` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:136` | `Frame range {start}-{end} must satisfy 0 <= start < end <= {}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:315` | `Stdio media source requires its exact published output port` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs:345` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/✏️editor/🦀️.rs:293` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🏢️cobie/✏️editor/🦀️.rs:285` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🤝️cv20/✏️editor/🦀️.rs:285` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧮️sav/✏️editor/🦀️.rs:285` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/✏️editor/🦀️.rs:283` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs:115` | `Template application payload is missing` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs:140` | `Template applications require their retained native tool job` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/🦀️.rs:169` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs:150` | `The BCF document changed before this cell draft was applied.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs:358` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/✏️editor/🦀️.rs:173` | `The byte editor contains an odd digit count or a non-hexadecimal digit.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/✏️editor/🦀️.rs:413` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:339` | `The CSV document changed before this table draft was applied.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs:631` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/1️⃣cc1/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/2️⃣cc2/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/3️⃣cc3/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/4️⃣cc4/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/5️⃣cc5/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/6️⃣cc6/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs:333` | `The TSV document changed before this table draft was applied.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs:591` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/workbook.rs:16` | `Ein Arbeitsblatt hat bereits diesen Namen.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/workbook.rs:18` | `Eine Arbeitsmappe muss mindestens ein Arbeitsblatt enthalten.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs:544` | `Choose a range of vacant, unmerged cells outside any existing array.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🏅️standards/🔖️8.0/🪆️subsets/✳️any/✏️editor/🦀️.rs:162` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/📏️strict/✏️editor/🦀️.rs:231` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🔄️transitional/✏️editor/🦀️.rs:239` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs:532` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs:379` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/✅️valid/✏️editor/🦀️.rs:299` | `The XML document has no root node to edit.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/✅️valid/✏️editor/🦀️.rs:301` | `The addressed XML node is not a text node.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/✅️valid/✏️editor/🦀️.rs:498` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:293` | `The XML document has no root node to edit.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:295` | `The addressed XML node is not a text node.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs:492` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs:65` | `Native paint: {profile_name}, {}-bit samples{range}{interlace}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs:337` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:328` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/✏️editor/🦀️.rs:309` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:163` | `The document changed before this cut was applied. / Das Dokument wurde vor dem Schnitt geändert.` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:312` | `Stdio media source requires its exact published output port` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs:344` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/✏️editor/🦀️.rs:180` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/✏️editor/🦀️.rs:180` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs:180` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs:527` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/✏️editor/🦀️.rs:470` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/🏅️standards/🔖️ascii/🪆️subsets/✳️any/✏️editor/🦀️.rs:267` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/4️⃣ac1018/🪆️subsets/✳️any/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🏅️standards/🔖️r12/🪆️subsets/📰️header/✏️editor/🦀️.rs:269` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs:217` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/✏️editor/🦀️.rs:298` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/✏️editor/🦀️.rs:180` | `The compression summary must contain valid method, windowBits, levelHint, and presetDictionary field` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/✏️editor/🦀️.rs:368` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/✏️editor/🦀️.rs:268` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🦀️.rs:266` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any/✏️editor/🦀️.rs:267` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🛜️i-json/✏️editor/🦀️.rs:480` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🧱️base/✏️editor/🦀️.rs:471` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎞️animation/✏️editor/🦀️.rs:249` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/✏️editor/🦀️.rs:258` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📐️cad/✏️editor/🦀️.rs:249` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/✏️editor/🦀️.rs:249` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📦️object/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/✏️editor/🦀️.rs:249` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔊️audio/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔤️text/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/✏️editor/🦀️.rs:313` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/✏️editor/🦀️.rs:307` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/✏️editor/🦀️.rs:251` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/✏️editor/🦀️.rs:249` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/✏️editor/🦀️.rs:255` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧰️kit/✏️editor/🦀️.rs:250` | `Unknown body: {body_key}` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs:336` | `Unknown body: {body_key}` |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs:136` | `Source budget absent` |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs:138` | `Source budget absent` |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs:201` | `Source scope budget absent` |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs:204` | `Source scope budget absent` |
| `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs:207` | `Source scope loan absent` |
