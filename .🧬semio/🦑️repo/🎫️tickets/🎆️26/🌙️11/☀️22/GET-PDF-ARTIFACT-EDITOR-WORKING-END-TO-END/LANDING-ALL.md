# 🛬️ Combined landing order (2026-12-23)

**Nothing has landed and no Rust in these patches has been compiled.** All 36 steps apply to the live tree as of 17:35, without fuzz. Rehearsal and test results: `LANDING-ALL/REHEARSAL.md`.

## How to land
**Freeze:** the editor is served from the live tree. Nothing lands until the parent session gives its go after the first browser checks (not before about 20:30). `T` = this ticket folder.
```sh
python3 "$T/LANDING-ALL/land.py" check       # everything still open, on copies, changes nothing
python3 "$T/LANDING-ALL/land.py" apply 4     # lands all open steps up to step 4
python3 "$T/LANDING-ALL/land.py" revert      # undoes the last apply
python3 "$T/LANDING-ALL/land.py" list        # what has landed
```
It writes only if every step applies without fuzz and no file changed meanwhile, and it does not revert files someone edited since. Use only this script: a patch landed by hand is not in its record. It lands one group at a time and refuses to go past the end of a group; steps 31, 32 and 33 to 36 land only as whole groups. It is a working tool: delete it when everything has landed.

Land in groups and compile each group before the next one, so an error points at few patches.

## Order
| # | Patch | Owner | Files | Commands below |
| --- | --- | --- | --- | --- |
| 1 | `HOST-SUITES/host-fault-effect.patch` | host lane | 8 | A, TS |
| 2 | `SMALL-FUEL/small-fuel.patch` | large files | 3 | A |
| 3 | `IMPORT-SAFETY/import-safety.patch` | large files | 46 | A, TS |
| 4 | `IMPORT-SAFETY/view-only-pdf.patch` | large files | 3 | A |
| | **stop: compile and test A** | | | |
| 5 | `REMOTE-DELIVERY/remote-delivery.patch` (A2) | large files | 20 | TS |
| 6 | `REMOTE-DELIVERY/folder-read-back.patch` | large files | 16 | TS |
| 7 | `RUST-DELIVERY/rust-delivery.patch` | large files | 43 | D |
| 8 | `IMPORT-SAFETY/receipt-race.patch` (B) | large files | 5 | B |
| 9 | `IMPORT-LANE/import-lane.patch` (B) | large files | 7 | TS |
| | **stop: compile and test B and D** | | | |
| 10 | `HOST-SUITES/host-wgpu-jobs.patch` | host lane | 8 | TS |
| 11 | `HOST-SUITES/remove-surface-view.patch` | host lane | 6 | TS |
| 12 | `LANDING-ALL/host-wgpu-faults.landing.patch` | host lane | 8 | TS |
| 13 | `HOST-SUITES/host-bridge-suites.patch` | host lane | 4 | TS |
| 14 | `🖥️wgpu-device-layout-seed.py` | layout script | 5 | W |
| 15 | `LANDING-ALL/wgpu-rust-refusal-notice.landing.patch` | host lane | 5 | W |
| 16 | `LANDING-ALL/wgpu-rust-job-tasks.landing.patch` | host lane | 11 | W, TS |
| 17 | `HOST-SUITES/remove-orphan-operation-publications.patch` | host lane | 1 | none |
| 18 | `LANDING-ALL/image-refusal.landing.patch` | PDF editor | 13 | P |
| 19 | `original-media-refusal.patch` | PDF editor | 5 | TS |
| 20 | `copied-word-gaps.patch` | PDF editor | 3 | P |
| 21 | `LANDING-ALL/import-notice.landing.patch` | PDF editor | 20 | P, W, TS |
| 22 | `LANDING-ALL/accepted-types.landing.patch` | PDF editor | 12 | P, W, TS |
| | **stop: compile and test P and W, then TS once over everything** | | | |

| 23 | `IMAGE-DROP-PASTE/command-reply-fault.patch` | drop and paste | 4 | TS |
| 24 | `IMAGE-DROP-PASTE/media-intake-react.patch` | drop and paste | 16 | TS |
| 25 | `IMAGE-DROP-PASTE/media-intake-pdf.patch` | drop and paste | 4 | P |
| 26 | `LANDING-ALL/wgpu-original-media-browser.landing.patch` | drop and paste | 12 | W, TS |
| 27 | `LANDING-ALL/wgpu-media-drop.landing.patch` | drop and paste | 17 | W, TS |
| 28 | `IMAGE-DROP-PASTE/wgpu-browser-progress.patch` | drop and paste | 11 | W, TS |
| 29 | `LANDING-ALL/wgpu-native-media.landing.patch` | drop and paste | 33 | W |
| | **stop: lock file step (below), then compile and test** | | | |
| 30 | `IMAGE-SIZE-LIMIT/image-limits-guest.patch` | image size limit | 11 | P |
| 31 | `LANDING-ALL/image-limits-hosts.landing.patch` | image size limit | 15 | W, TS |
| | **stop: compile and test P and W** | | | |
| 32 | `IMAGE-SHARING/image-sharing.patch` | large files | 17 | S |
| | **stop: compile all PDF crates with tests** | | | |
| 33 | `ATOMIC-ADMISSION/1-hub-admission.patch` | atomic admission | 12 | X |
| 34 | `ATOMIC-ADMISSION/2-browser-worker.patch` | atomic admission | 25 | TS |
| 35 | `LANDING-ALL/3-rust-sync.landing.patch` | atomic admission | 15 | D, W |
| 36 | `ATOMIC-ADMISSION/4-guest-carrier.patch` | atomic admission | 4 | X |
| | **separate stop: rebuild hub, all hosts and all plugins together** | | | |

**Conditions.**
- **14:** its note says it may run only after the launch agent has served the editor.
- **29:** adds dependencies in steps 27 and 29, so lock files change, and **not only the root one**: also `🧰️framework` and the two services locks under `✏️s/🧑‍💻dev`. `repo dependencies lock` has to cover them all; nobody has run it. Step 33 changes the lock of `🌎️hub` the same way. The table is in `LANDING-ALL/TYPE-CHECK-23-36.md`.
- **32:** only after its own go and after the three `file` values in the fixture `🖼️image-export-bytes` are recorded from the version **before** this step, with the pixels confirmed by an independent reader.
- **33 to 36:** only together, after the first launch, with hub, hosts and plugins rebuilt at the same time, and released only after a real run with two users. An old host cannot read the new messages.
- Not in the order: `FORWARDED-EDITS/interface-batch.patch` (first slice).

### Corrected copies
`LANDING-ALL/<name>.landing.patch` is used in place of the owner's patch, which is untouched. Only the large-files session writes there; owners report corrections to it.

| Patch | Error in the original | Correction |
| --- | --- | --- |
| host-wgpu-faults | two overlapping `observe()` calls could acknowledge a page twice; found by an existing test | by the owner: every turn is recorded before anything is awaited; the test is unchanged |
| image-refusal | `ShellSide` got the field `pages`, 13 places did not (five break it alone, the rest come from steps 3 and 8) | field added |
| import-notice | wrong import path, so the signed-in worker does not load; `generic_import_notice` not visible to the window-actions crate (owner) | both fixed |
| import-notice, accepted-types | **product error, found by an existing test:** a fault page of a *replaced* actor was told as the current actor's, because the current actor was passed on instead of the page's own | told only when the page comes from the current actor; the test is unchanged, a new one names the rule |
| wgpu-rust-refusal-notice | a test crate does not import `classify_publication_fault_notice` | import added |
| wgpu-native-media | `clipboard_media` looked up in the wrong crate, and that crate missing as a dependency of `shell-doc-open` | both fixed; no dependency cycle |
| image-limits-hosts | a test expects the old size-limit sentence | new sentence; the wording change is the purpose of the patch |
| 3-rust-sync | `=> return;` inside `match` in the native and the wasm actor (syntax); two tests count 10 rejection codes, the patch adds the eleventh | fixed; 11 |
| wgpu-rust-job-tasks (for steps 10 to 16), wgpu-original-media-browser (for steps 23 to 29) | **the wgpu browser build would have failed:** four and five newly imported modules are missing from the bundle's module list in `🔣️taxonomy.json` and from the generator inputs | both lists completed; the bundle was built on copies at every stop, 4 to 36 |
| wgpu-media-drop | the law over the native window code cannot parse `c"…"` and `unsafe extern` | same code in the older notation; the law is unchanged and passes |

### My other test corrections, checked again
| Test | Verdict |
| --- | --- |
| `💾️natural-scope`, `📬️document-observer` (step 6) | the test stand-ins lack `readBack.revision` and `readBack.held`. The type requires `readBack`, and the one place in the product that builds the object always sets it. The tests were incomplete, the product is right |
| `💾️media-export-and-natural-files` (step 9) | the stand-in lacks `manifest` and `appIdByInstance`; the product's scope always has both. The test was incomplete |

### Fails without any patch, not a regression
`🧪️tests/🗞️wgpu-typed-operation-reply`, test "splits one interactive job's reply into decodable frames and owed acknowledgements": it expects the receiver of an acknowledgement as text. The interface defines `instance-id` as `u32`, the product sends a number, and the newer law `🎭️actor/🧪️tests/🗞️typed-operation-page` checks for the number and passes. The old expectation is wrong. Not changed.

## Commands
One compiling command at a time, all through the gate. None of them has been run on the patched tree.
```sh
PDF='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml'; export CARGO_GATE_PRIORITY=5
```
**A**, steps 1 to 4 (`a-route` first if disk is short; it is the real compile check)
```sh
sh "$T/cargo-gate.sh" a-manifest test --lib --no-fail-fast --manifest-path 🧰️framework/Cargo.toml -p semio-framework-manifest-actions
sh "$T/cargo-gate.sh" a-port test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-backbone
sh "$T/cargo-gate.sh" a-route test --lib --no-fail-fast --manifest-path "$PDF" -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -- natural_file_route natural_source_route media_route_opens --nocapture
sh "$T/cargo-gate.sh" a-rest test --lib --no-fail-fast --manifest-path "$PDF" -p semio-s-artifact-stdio-pdf-pdf17-save-route-tests -p semio-s-artifact-stdio-pdf-mut-family-11 -- component::controlled registered_pdf_over_the_output_ceiling
sh "$T/cargo-gate.sh" a-reload test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-plugin-tests-07-3
```
Expected failure: `natural_file_route_exports_images_to_the_recorded_bytes`, until its bytes are recorded. `a-reload` compiles many plugin crates again in the root workspace; run it when disk allows, before a release.

**B**, step 8
```sh
sh "$T/cargo-gate.sh" b-route test --lib --no-fail-fast --manifest-path "$PDF" -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -- natural_file_route natural_source_route --nocapture
```
**D**, step 7
```sh
sh "$T/cargo-gate.sh" delivery-sync test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1
sh "$T/cargo-gate.sh" delivery-sync-2 test --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync-tests-2
sh "$T/cargo-gate.sh" delivery-mcp test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-mcp -p semio-os-mcp-workspace
sh "$T/cargo-gate.sh" delivery-shell check --all-targets --manifest-path Cargo.toml -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-native-probe
sh "$T/cargo-gate.sh" delivery-wasm check --manifest-path Cargo.toml --target wasm32-unknown-unknown -p semio-os-store-sync-wasm -p semio-renderer-wgpu-program-bridge
```
**P**, steps 18, 20, 21, 22
```sh
sh "$T/cargo-gate.sh" picker-jpeg6 test --lib --no-fail-fast --manifest-path "$PDF" -p semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests
sh "$T/cargo-gate.sh" p-editor test --lib --no-fail-fast --manifest-path "$PDF" -p semio-s-artifact-stdio-pdf-page-editor-tests
```
`editor-build-loop.sh`, if it runs, starts `p-editor` by itself.

**W**, steps 14 to 16, 21, 22. The host lane wrote these with the framework manifest; the packages belong only to the root workspace, so they would have failed at once. Corrected here:
```sh
sh "$T/cargo-gate.sh" rs-jobs test --manifest-path Cargo.toml -p semio-plugin-host-shard --test spawned_job_event_replay
sh "$T/cargo-gate.sh" rs-notice test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-shell-tests-docs-1
sh "$T/cargo-gate.sh" rs-layout test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-renderer-wgpu-shell-tests-chrome-3
sh "$T/cargo-gate.sh" rs-native test --lib --no-run --manifest-path Cargo.toml -p semio-renderer-wgpu
sh "$T/cargo-gate.sh" rs-wasm build --manifest-path Cargo.toml -p semio-renderer-wgpu --lib --target wasm32-unknown-unknown
```
After steps 27 and 29, additionally:
```sh
sh "$T/cargo-gate.sh" w-intake test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-renderer-wgpu-canvas2d-host -p semio-ui-wgpu-hosting
```
**S**, step 32: every PDF crate with its tests, compiled only; then `a-route` and `p-editor` again.
```sh
sh "$T/cargo-gate.sh" s-pdf-all test --lib --no-run --workspace --manifest-path "$PDF"
```
**X**, steps 33 to 36. The owner named the root workspace for all; the three hub packages belong to the hub workspace, and `semio-os-kernel-store-backbone` does not exist (`semio-os-store-backbone` does). Corrected:
```sh
sh "$T/cargo-gate.sh" atomic-wire test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-framework-replication-causal -p semio-os-store-operation-wire -p semio-os-store-backbone
sh "$T/cargo-gate.sh" atomic-sync test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1
sh "$T/cargo-gate.sh" atomic-db test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-kernel-db-artifact-engine -- original_group
sh "$T/cargo-gate.sh" atomic-laws test --no-fail-fast --manifest-path 🌎️hub/Cargo.toml -p semio-hub-hostile-input-laws -- atomic_admission_laws
sh "$T/cargo-gate.sh" atomic-hub test --no-fail-fast --manifest-path 🌎️hub/Cargo.toml -p semio-hub-route-models -p semio-hub-document-routes
sh "$T/cargo-gate.sh" atomic-wasm check --manifest-path Cargo.toml --target wasm32-unknown-unknown -p semio-os-store-sync-wasm
```
Then rebuild the hub, all hosts and all plugins, and do the run with two users.

**TS**, after each group that changes TypeScript
```sh
sh "$T/gate-run.sh" ts-landing-all sh "$T/LANDING-ALL/typecheck-all.sh"
```
The suites run on copies without compiling: `sh "$T/LANDING-ALL/suites.sh"` (see `REHEARSAL.md`).

Commands without a stated owner that I added: `a-reload`, `b-route` (gate form), `picker-jpeg6`, `p-editor`, `rs-layout`, `w-intake`, `s-pdf-all`, `ts-landing-all`. I checked that every package named here exists in the workspace its command uses, not that the commands run.

## Type check by reading
Every place that uses a changed item, searched without a compiler (`LANDING-ALL/TYPE-CHECK-*.md`).
- **Steps 1 to 4:** three certain compile errors in step 3, fixed in the patch: a function called across a crate border that points the other way (would have stopped the whole plugin runtime), and two type errors in the natural-route tests. One unsound reference in new code replaced.
- **Steps 5 to 22:** three certain errors (steps 8, 9, 15), fixed. Steps 8 and 9 in the patches themselves.
- **Steps 23 to 36:** four errors that stop the build (steps 29 and 35) and three tests that would have failed (steps 31 and 35), fixed in corrected copies.
- **Only a compiler can settle:** borrows and `Send`, macro output and derives (above all `PdfSampleBytes`), macOS and Windows calls, wasm-only code, large TypeScript unions.

## Suite results
**Steps 1 to 22, rerun 2026-12-23 17:41 to 18:00 with the corrected patches: no new failure.**

| | Files | pass | fail | ran no test |
| --- | --- | --- | --- | --- |
| patched | 438 | 336 | 75 | 27 |
| unpatched, only files that failed when patched, direct neighbours and named suites | 193 | 84 | 82 | 27 |

- Every test that fails with the patches fails without them too. Many of those fail because of the test set-up (no build output, no browser). Five suites that failed before now pass. No passing test is missing.
- One more error of mine was found on the way: the stand-in in `💾️media-export-and-natural-files` was completed in the wrong test. Corrected in step 9, the suite then passed (20 of 20). Only this suite was run again after that; the other changes since the start of the rerun are Rust (step 3).
- The selection of tests for this run reached two import levels, so it missed the browser bundle law, which failed from step 10 on. Fixed (see corrected copies).
- **Steps 1 to 36:** first full run: 588 files, 448 pass; two new failures, both product errors, both fixed. Repeat from scratch with the final patches, three import levels deep: **stopped at 18:32 to free memory for the launch build, no result.** It has to run before step 10 lands.
- Not run: anything Rust, the typecheck, the app.
