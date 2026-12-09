# Hub descriptors, catalog and arena tests (status 2026-12-08, paused for the pane build)

## 1. Semio descriptor: carving entry

- **Entry:** `semio_hub_stdio_semio|host` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json` (line 74). A previous agent had added it at 4360/4620 MB with its corpus row `listed-hub-semio-aggregate-host-library-declared-budget` in `🧪️tests/🧢️unit-ceiling/🔣️.json`. I re-measured three times (peak resident of the rustc process, sampled every 0.5 s): 4962784 KiB, 4967504 KiB and 4962784 KiB, so 4851 MB. Entry is now measured 4851, budget 5336 (within 1.1 times). The test title in `🧪️tests/🧢️unit-ceiling/🟦️.ts:106` says 4851.
- **Unit-ceiling test:** 14 pass, 1 fail. The failure is not ours: `expect(...).toThrow("Unknown worker class")` at `🟦️.ts:127` receives `invalid native-build.admission.unknown-worker-class`, an in-flight message change by another agent. Two corpus fixtures (`listed-crate-other-target-is-unlisted`, `family-wrong-target-is-unlisted`) broke because the same agent now lists those units for `host`; I moved them to `semio_hub_cad_component` and `semio_hub_norm_eurocode_editor`, which are carved or in a family for wasm only.
- **BLOCKER, descriptor test not run:** the compile of `semio_hub_stdio_semio` is still cancelled by the warden, now with reason `cap` (not the 1536 MB ceiling): footprint 9845 to 10134 MB against the 9830 MB `local-unit` cap, 14 s after it passes 4.7 GB (`~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`). Resident memory stays about 4.9 GB because the rest sits in the compressor, so the real footprint is about 10 GB. Grants do not help (10200 MB requested, 7153 MB granted; the cap still applies), and `-Zthreads=1` for that crate did not change the peak. The unit needs the carve its entry names (`split-app-fleet`: split the aggregate by member) before `descriptor_is_fresh` can run for semio and before the hub `editor_catalog` test (which links the whole fleet) can run.

## 2. Descriptor freshness (11 components)

Not run to completion. Every run died on disk: the guard aborts at 11 GiB free (`guard abort: disk 11 GiB free`), the last one for `semio-hub-stdio-text-component` (exit 143). The coordinator then stopped all cargo jobs and deleted the host target, so the next runs are full builds. No descriptor pair was changed by me. The earlier regeneration (see `integration.md`) of component, image, binary, office, media, mesh, bim, pdf, cad and text stays unverified.

## 3. Hub `editor_catalog`

Not run (needs the semio aggregate, see blocker).

## 4. Arena tests: green

Root cause in two parts:
1. The three tests needed a registered Source; they now open `semio_ui_contract_values::testkit::UiArenaFixture::new()` (already present when I arrived).
2. The fixture closes only value pages, so a render still alive at the end of the test left built-node pages in the retirement queue ("UI arena descendants remain borrowed at lifetime closure"). Both tests now `drop(recovered); drain();` after the last assertion. Also, the table test priced "complete" as exactly the measured body, but the window kit starts a row only while the arena still prices a whole row (`UI_VALUE_ROW_COLLECTIONS`), so the last row of `tsv-read-only-headers` (17 of 18 rows) was refused; `complete` now adds `ui::UI_VALUE_ROW_COLLECTIONS`, as the details test's `complete-plus-one-row` share does.

Exact result lines (`semio-s-artifact-stdio-contract`, host target):
- `details_arena_headroom`: `test result: ok. 1 passed; 0 failed`
- `details_node_budget`: `test result: ok. 2 passed; 0 failed`
- `table_arena_headroom`: `test result: ok. 3 passed; 0 failed`

Files: `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧪️tests/🎟️details-arena-headroom/🦀️.rs`, `.../📊️table-arena-headroom/🦀️.rs`.

## Next steps once the pane build has finished

Run `hub-descriptors.sh` one component at a time (`MIN_DISK_GIB=12`), starting with text, then each of the others; the semio, component-catalog steps wait for the aggregate split.
