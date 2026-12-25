# 🔬️ Type check of l2n and l3 against lane p230fe3 (2026-12-24)

Metadata-only `rustc` (nightly-2026-07-20), one job at a time, no cargo, no `repo`. Lane `…/.l/f252/x/p-1d6af6d1/m/u/l/p230fe3` (read only), base `/private/tmp/p6/app`. Highest rustc resident memory seen: 534 MiB.

## Verdicts

| tree | checked | from the lane | errors left | time |
| --- | --- | --- | --- | --- |
| l2n | 381 | 529 (of 1118) | 0, no source change needed | 15:03–15:10 |
| l3 | 602 in the last pass (618 before) | 523 (of 1148) | 0 | 15:11–15:32, confirmed about 15:45 |

- l2n: the Rust files changed after the 15:17 freeze (surface paint, world scene) are read by no crate of the `semio-hub-raster-component` closure. `semio-framework-surface-paint*` is not in that closure.
- l3: between the two passes 10 `semio-ui-*` / `kernel-ui` crates became identical to the lane again, so they were taken from it. The last pass includes the blob-store edits another agent made up to 15:21.

## Not covered

- `#[cfg(test)]` code and test crates: **no test was compiled or run**, including the restated undo law and the new JSON/layered rebase laws.
- Code generation and link (step 3 of `l3-next-build-plan-2026-12-24.md`), descriptor, full build.
- The `Cargo.lock` edits below were made by hand and not validated by cargo.
- Warnings are capped (`--cap-lints allow`).

## Fixes in l3

| cause | where | fix |
| --- | --- | --- |
| missing dependency `semio-plugin-media-export` | plugin instance `docs-envelope`, `ladders` | added to both manifests; `Cargo.lock`, `hub`, `s` locks |
| invalid syntax `const [TILES, METADATA]` (28 errors in raster-model) | raster `🧬️schema/📸️snapshot` | two constants |
| closure cannot express the returned lifetime | host pixel pipeline `🧭️load-order` | nested `fn rank` |
| `set_stage` value as match arm type | `📋️clipboard/✂️copy` | block with `;` |
| `terminal_is_empty` ambiguous over `A` (2) | `🔤️layer-content/🧵️work`, `🎞️reserved-import/📂️file` | fully qualified call |

## Behaviour changes in l3

1. `l3-json-import-rebase.patch` applied (JSON and layered imports rebase, with laws).
2. Undo during an import with no later edit cancels it. l3's code already did this (`cancel_newest_pending_command`), so only the law changed: `an_undo_during_an_import_keeps_the_photo` is now `an_undo_during_an_import_cancels_the_import` (no photo layer, the earlier edit stays); the unused undo arm of `import_around` is gone.
3. The picked-file import shows an EN/DE progress hint (ported from l2n). Wording differs: l3 applies other edits during the import, so it says one can keep working, cancel, and undo cancels until something else is changed.

colour's l2n plugin changes (`cancel_unpublished_preparation`, its undo route) were not ported: l3's queue already covers them.

## l2n changes to port to l3 (from a file comparison l2 → l2n against l3; not ported)

- Surface paint engine: `gesture` (incl. `settling`, new `retouch-preview`), `keyboard`, `pixel-tools`, `transform-tool`, `view-aids`, `raster-host`, the transform crate split.
- `♾️infinite/🌍️world/🧱️scene` and `🎲️board/…/🕸️dag/🗃️model` (Rust).
- content's ask-before-supersede dialog (`ShellHelpers/🧊️static-site/🚧️supersede`), transient notice and other `ShellHost` changes.
- Image limits: `admit_header` / `admit_mutations`, `header-extent` and `over-budget-png` fixtures and tests, `🥣️photo` test crate, `🪫️photo-import-probe`.
- Transpile receipt optimization (TypeScript).

The comparison marks further files as differing in both trees (l3 has its own work there); those need a reading, not a copy.

## Script changes (`l3-lane-check.py`, first real run)

- Lane units: libraries the hub record does not name are picked by features and unchanged inputs; only crates needed by a rebuilt one are checked.
- Renamed dependencies (`package =`) keep their alias as extern name.
- 1,280 MiB watchdog, stop under 14 GiB free, `pause` file, `threads=2`, `why.json`.
