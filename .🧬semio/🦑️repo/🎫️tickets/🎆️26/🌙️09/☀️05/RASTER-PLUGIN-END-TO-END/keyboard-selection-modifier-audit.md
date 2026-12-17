# Keyboard Selection Modifier Audit

Rectangle and ellipse selection cannot use the canvas's subtract or intersect modifier at keyboard commit. `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx:293–296` maps Alt, Control or Meta to subtract, and Shift combined with one of those to intersect. However, the guard at lines 321–323 returns before the rectangle/ellipse Enter handling at lines 363–368 whenever any of Alt, Control or Meta is held. The same guard explicitly permits modified Enter for Wand and modified Space for Lasso. A user can still choose a selection mode through the UI; the defect is the unavailable modifier-based keyboard commit, not a claim that subtract and intersect are entirely inaccessible.

A focused mounted regression belongs in `✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx`, alongside the existing pointer selection-intent cases at lines 163–179 and keyboard Lasso modifier cases at lines 586–588. For each of rectangle and ellipse, use the existing controlled overlay, extend a rectangle with Shift+Arrow, and dispatch Enter with Alt, Control and Meta individually and with Shift. Assert exactly one `selectPixels` call with the original intrinsic path and `subtract` or `intersect`; also retain unmodified and Shift-only behavior and Ctrl/Meta+A and D shortcut tests. A narrow repair is to allow modified Enter through the first guard only for rectangle, ellipse and existing Wand, leaving other modified keys to the shell. Validate the keys against platform-reserved shortcuts and document the intended chord in both English and German.

The same editor's English and German accessible descriptions say Enter or Space paints, fills or selects and also say Space pans except with Lasso. The handler uses Space to stamp Brush and Eraser, but not Bucket, Wand, rectangle or ellipse, so that guidance is inconsistent independently of the modifier issue. Fix the described supported keys and pan behavior together with tests rather than assuming Space is equivalent to Enter for every tool.

This is a source-level finding. No headed browser or tests were run in this audit.

## Correction and Verification

The guard now permits modified Enter for rectangle and ellipse alongside Wand, leaving other modified keys to the existing shortcut handlers. The language-neutral fixture covers replace, add, subtract and intersect for each shape. Mounted tests check the exact selection command and intrinsic path; Ajv independently validates each emitted payload against the selection schema. The same focused suite retains the existing Control/Meta+A and D shortcut tests.

The actual original guard extracted into the ticket probe failed all 12 modifier cases in `20261213T175726204Z-46577-oe1916`; the corrected guard passed them in `20261213T175759808Z-47067-1y4jnc`. The full mounted red run was cancelled before admission for insufficient capacity. The maintained focused suite passed 119 of 119 tests with a 512 MB reservation in `20261213T175829887Z-48488-u101xl`. Generic `repo test-file` stopped during unrelated CAD config discovery in `20261213T175759813Z-47068-92qkpd`; the successful run used the existing focused Vitest configuration through the repository tool registry. The subsequent headed normal React run `20261213T175837518Z-48733-yg0319` pressed Alt+Enter to subtract the center of a 7 × 5 marquee. Bucket filled precisely the remaining 34 pixels. The independent exported 512 × 512 RGBA check matched fill, Undo and Redo. [Headed fixture](keyboard-marquee-subtract-browser.ts).

Live three-file SHA-256 readback after the separate accessible-help edit, run `20261213T175904960Z-50452-9rar54`:

- `✍️editing/🟦️.tsx`: `cff738a3a7b9e0da8eb0d69d32dd0c3b67ea6f7117e2e379c4259eea6f55a23d`.
- `✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx`: `d76b8a6516716a6010b4721a15edfd44b4c4fb5e95cdf8194d06042522bceb5e`.
- `✍️editing/🧪️tests/🧫️fixtures/🖱️selection-focus/🔣️.json`: `7003f503cd808eec73a23b91b90a0158adb1df2dde7d96c8ce4f63f3716eca58`.

## Accessible keyboard help

The editor now describes the actual keys for the active tool in English and German. Headed normal React run `20261213T180004996Z-52716-au0jdo` verified the accessible descriptions for Brush, Bucket, Marquee, Wand and Lasso in both languages. Brush advertises Enter or Space to stamp, Bucket and Wand advertise Enter for the tool and Space-drag to pan, and Lasso advertises Enter to add vertices and Space to finish. [Headed accessibility fixture](paint2d-keyboard-help-browser.ts).

The three live product files were read back byte-for-byte from a local recovery archive in `20261213T180055499Z-55280-jemo6x`. Archive SHA-256 `40d6ba09e494d232e2cfb26e969da03bd0fca9ce4b4fc67760dd365a53a23aa0`.
