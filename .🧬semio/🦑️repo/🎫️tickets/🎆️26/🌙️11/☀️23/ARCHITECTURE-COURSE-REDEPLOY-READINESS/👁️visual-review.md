# 👁️ Visual Review of the Redesign (Coordinator, 2026-12-18)

Checked on the live dev page (6061, proctor 8791) after WP-A..E, before integration finished.

## Verdict

A large step forward: prominent page titles, content-sized tiles with real previews, accent reserved for the primary action and a slim selection indicator, grouped settings with real switches, a clean challenge chooser. Not yet "perfectly handcrafted": the defects below are visible at a glance.

## Defects

| # | Screen | Viewport | Defect | Expected |
|---|---|---|---|---|
| 1 | Top bar | 375, 390 (overview) | the brand logo is clipped at the right edge after "DE" | every bar item inside the viewport; brand placement per spec 5.2 on phones |
| 2 | Top bar | 1440 | the brand logo touches "Einführung" (no gap); title not optically centred between the nav group and the status group | a defined gap token between groups; the brand block centred in the free space or left-aligned with its own gutter, consistently at every width |
| 3 | Footer | phones (375, 390) | two icon-only round buttons both showing a check (saved status? pets?) and a lock: unlabeled and unintuitive | each footer control says what it is (icon + short label, or an accessible pill like "Gespeichert" / "Tierchen"); no two controls with the same glyph meaning different things |
| 4 | Settings | 1920 | the two-column block (≈ 58 rem) is anchored left with a ≈ 155 px gutter and leaves the right third empty; the title block is not aligned to a centred content column | page column centred (same column as title), consistent with the overview's container at every width |
| 5 | Settings | 375 | "Farbschema" folds into icon-over-label cells while "Sprache"/"Textgröße" stay inline: mixed control shapes in one card; cell heights uneven | one consistent fold rule per card; equal cell heights |
| 6 | Quiz page | 390 | the sticky "Starten (Mittel)" button floats over the challenge cards with no backing bar; card text shows through behind it | a sticky action bar with surface background, top hairline and safe-area padding, content padded so nothing hides behind it |
| 7 | Overview, quiz page | 1440 | the pets stand on the footer line over tile content ("Fingerübung Large-…", "Weiter: Lüften") | content reserves the pets' lane (bottom padding equal to the pet strip) or pets stand on the footer line outside content |
| 8 | Welcome step | 1440 | the course logo floats alone between the title and the paragraph | logo in the title row (left of the title) or removed |
| 9 | Introduction | 375 | (WP-E note) the quizzes tile is taller than the room above the sheet; only its heading and first row stay visible | the sheet collapses to a compact height for tall targets, or the step targets the tile header |
| 10 | All | 430, 1024×1366, 1920, 2560, dark | not yet swept by WP-B/D | a full sweep and fixes |
