# Browser Route Locales (2026-12-05)

Extends the checked-in suite `✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/` with a language axis. Paths below are relative to `✏️s/🔌️plugins/📕️norm`.

## How the locale is chosen and what a missing translation looks like

- Play takes the language from the browser locale (`navigator.language`, Playwright `locale`); an unsupported locale shows a language choice (`[data-slot="play-language-choice"]`), a supported one sets `html lang`. The suite starts a fresh browser per route and locale (`en`, `de`) and asserts `html lang` equals the locale.
- The label layer (`semio_ui_locale`) refuses blank cells at load, so a missing translation never shows as a marker in the rendered shell. It shows as: a raw key or humanised id, a template marker, an unnamed control, or the English text in the German run.

## Suite changes (one JSON table drives everything)

- Schema (`🧪️tests/🛣️browser-routes/🧬️schema/🔣️.json`): `Locale` enum, table `locales`, `locale` check, evidence fields `locale`, `lang`, `texts`, `unnamed`, route `shared` allowlist, policy `rawKeyPatterns`, `sharedPatterns`, `sharedTexts`, `wordPattern`.
- Verdict (`⚖️verdict`): `untranslatedTextsV1` and the `locale` check: lang mismatch, unnamed controls, raw key or marker texts, and (German run, paired with the English run of the same route) texts identical in both languages that are sentence-like and not shared. Shared: loanwords (Chat, Editor, Status, Demo), element ids, result rows, formulas, German statute names, per-route data strings.
- Oracle (`🐍️.py`): same rules in plain Python; 15 routes, 35 verdict rows, 12 remedy rows, 0 mismatches.
- Driver: opens each route in `en` and `de`, collects visible texts and attributes of the whole shell (panes, outliner, results), unnamed controls and `html lang`; the German run is judged against the English run.

## Findings on the live preview http://127.0.0.1:6033 (before the source fixes)

English run: no failure on any route. German run: 11 of 15 routes reported English fallback strings (din18599, en1990, en1991, en1992, en1994, en1995, en1996, en1997, en1998, en1999, vdi3805, iso16757), `lang`, unnamed controls and faults were clean on all of them.

Root causes found in Norm sources and fixed (en and de):

1. Viewport field titles (`📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧊️viewport3d/🌈️fields/🦀️.rs`, `title()`): unknown ids were humanised identically for both languages ("Wind external", "Fire theta 600", "Distribution 3", "Combination:equ:6.10:Q office" and about 30 more). Now a known table plus parametrised families (`fire-theta`, `fire-temp`, `fire-demand`, `distribution`, `wind-net`) and a load-combination rule. Test: `🧪️tests/🧫️fixtures/🔣️field-titles.json` with `field_titles_match_the_language_agnostic_table...` in `🧪️tests/🔬️unit/🦀️.rs`.
2. Check part names (`✅️checks/🦀️.rs`, `part_text`): "Annex" and "national annex" in part designations stay English in the German summary and group-by-part labels; now "Anhang" and "Nationaler Anhang". Test `part_designations_speak_the_language_of_the_window`.
3. EN 1997 (`🗿️artifacts/🌍️en1997/.../⚖️checks/🦀️.rs` and `🏗️project-checks/🦀️.rs`): the design situation select offered tokens `bsP/bsT/bsA` while the document holds `persistent/transient/accidental`, so the select showed the raw value; choices and the remedy now use the wire tokens (labels were already bilingual).
4. ISO 16757 (`🗿️artifacts/📇️iso16757/.../✏️editor/🏷️field-meta/🦀️.rs`): the lifted outliner collection `subjects` had no label; added bilingual entries.

Left as data or notation, not translations: element ids and identifiers, formulas such as `cnom = 25 mm`, the machine notation `E_d = ... (6.10b leading=Q-office ...)` of EN 1990 combinations (parsed by the combination generator), `in water DN 50` (fixture data), `Silo`, `Tank`, `Zone 2`, German statute names (GModG, VDI 3805 Blatt), `Minimum x [m] ...` (the German word is identical).

## Status

- Offline suite parts pass (schema, verdicts, oracle, selection); the German run results above come from the preview as published before the source fixes.
- Not yet verified: the two new Rust unit tests (`repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-norm-contract --lib field_titles part_designations`) are queued in the capacity scheduler (the first attempt waited 3.4 hours in the capacity scheduler and then failed at argument parsing: cargo takes one test filter before `--`; relaunched with `-- field_titles part_designations`, log `🗑️generated/locales-cargo2.log`); and the German re-run on 6033 after the Norm components are rebuilt and republished (the preview owner must republish; I did not touch it). Until then the German batches keep flagging the fixed strings. Per the one-job policy no further repo job was started.
