# EN 1997 editor test failures (2026-12-09)

## Findings and fixes
1. `the_manifest_stitches_every_taxonomy_node`: stale expectations. `create_en1997_app` declares 3 modes and 9 window kinds (4 signature windows + outliner, properties, checks + viewport + diagrams). Test now asserts 3 / 9. The same stale 1 / 5 pair was in en1998 (3 modes, 8 kinds), en1991 (4 modes, 9 kinds) and din16798 (3 modes, 8 kinds); fixed there from their handcrafted workspaces.
2. `renders_the_computed_checks_without_an_evaluate_command`: not a wiring gap. A paint waits only `PAINT_BUDGET` (16 ms) for the retained live session, so the first paint of a heavy EN 1997 document shows "Evaluating…" (an unsettled `PaintedReport`). Added `context::render_settled` and `context::is_pending` (repaint like the host, bounded to 600 x 50 ms) and the test uses it; it also asserts the pending row is gone. The assertion was not weakened. Helper added to both EN 1997 context copies (`🧪️tests/🔬️unit/🦀️.rs` inline module used by the integration target, and `🧪️tests/🧰️context/🦀️.rs` used by handcrafted).
3. Signature window glyph test: the window is right, the test was stale. The signature kit (`signature_status_row`, design approach window) uses `status_glyph_text` (glyph + word: "✓ ...", "⚠ ...", "✗ ..."), while the test looked for the older `status_word` glyphs (✔ ▲ ✖) used by other norms' hand-built panels. Test now asserts the exact `status_glyph_text` of Pass, Warning and Fail in German is present (glyph and word).

## Static sweep of other norms
- Manifest counts: stale 1 / 5 fixed in en1998, en1991, din16798. All others already assert 3 or more modes and consistent kind counts (en1990, en1992, en1993, en1994, en1995, en1996, din18599, iso16757, vdi3805); din4108 and en1999 do not assert counts.
- ✔ ▲ ✖ assertions in en1998, din4108, din16798, din18599 use panels built on `handcrafted_panels::status_word` (those glyphs), so they are not stale; left unchanged.
- Checks-after-open timing: every norm has the identical single-paint test. It is a latent race for any norm whose evaluation exceeds 16 ms (heaviest candidates: en1998, en1993, en1994, din18599, en1992). Not changed without a build; apply `render_settled` from EN 1997 if one flakes.

## Verification status: NOT YET RUN
`repo cargo ... test -p semio-s-artifact-norm-en1997-editor` was attempted 5 times. Failures were infrastructure only: memory-warden cancellations (exit 143, 137), ENOSPC, and a refusal at 4.2 GiB free (needs 8 GiB; exit 75). One real compile error (helper only in the context file, integration target uses the inline module) was fixed. `repo cache gc --reclaim=10GiB` freed only about 2 GiB; volume now 3.1 GiB free (99%), so the build cannot start until other agents or the coordinator free disk. The last compile before the refusals had no code errors left.

## Changed files (under ✏️s/🔌️plugins/📕️norm/🗿️artifacts/)
- 🌍️en1997/.../✏️editor/🧪️tests/🔬️unit/🦀️.rs (counts, inline context helper)
- 🌍️en1997/.../✏️editor/🧪️tests/🧰️context/🦀️.rs (helper)
- 🌍️en1997/.../✏️editor/🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit/🦀️.rs
- 🌍️en1997/.../✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs
- 🫨️en1998, 🏋️en1991, 🌬️din16798 .../✏️editor/🧪️tests/🔬️unit/🦀️.rs (counts)
