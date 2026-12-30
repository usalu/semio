# Shape inspector locale import

The exact native Core report for `wfMXWE7` records E0433 on `Locale::De` in the Shape inspector's unavailable geometry row. The live editor file still had the same missing name. The panels crate already declared `semio-ui-locale`, and the adjacent numeric formatting obtains the locale from the existing CAD labels. Added `Locale` to the file's existing import from that crate. The row identity, English and German wording, and locale selection are preserved. The nearby row rendering resolves its other external names through existing imports, and this report lists no other compiler diagnostic.

Production path `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs`, SHA-256 `63a7bf25cc6a42988a1f92d59a2abd62612f034b9d82f15ccbba14e0e5161eea`.

The [neutral label fixture](production/fixtures/inspector-unavailable-label.json) and [source witness](production/check-inspector-unavailable-label.py) check the panels dependency, locale import, fixed row ID, and independently evaluate both branches in SQLite. They failed before the patch in `20261230T071041022Z-35493-65xcki` and passed in `20261230T071047875Z-37246-qwuysg`. No compiler or build ran for the fix.
