# 🎭️ Landing rehearsal, 2026-12-23

All 22 steps apply to one clone of the tree. **As prepared, the result would not build**: three patches need the corrected copies in this folder. Five TypeScript test files get new failures. Nothing Rust was compiled. `tsc` was not run.

## How to rerun
```sh
python3 -I rehearse.py                 # rebuild both copies, apply, report (about 10 min)
python3 -I rehearse.py apply           # only rebuild `all` from `base` (about 2 min)
sh suites.sh prepare                   # list vitest configs, find tests
sh suites.sh run all 40                # repeat until "0 still waiting"
sh suites.sh run base 40               # same
sh suites.sh report
```
Copies: `/private/tmp/claude-501/s/646697236898/scratchpad/rehearsal/{base,all}`. A file `<patch name>.landing.patch` in this folder replaces the owner's patch. Delete the three when the owners fix theirs, or the rehearsal keeps using the old copy.

## Order used
The order you gave, unchanged. No conflict made a move necessary. Strict `patch -p1 -F0`, no fuzz; offsets read with `git apply -v` (Apple `patch` does not print them).

Offsets only: step 15 `📡️js-calls-and-operation-publications/🦀️.rs` (+4, two hunks), step 19 `🧾️transfer-checkin-tutorial/🟦️.ts` (+1), step 21 `🧵️backbone-worker/🟦️.ts` (+1). Steps 23 `interface-batch` and 24 `image-sharing` apply on top (apply check only).

## Conflicts
No textual conflict. These `patch` cannot see:

| Patch | File | What | Collides with | Fix in the corrected copy |
| --- | --- | --- | --- | --- |
| 3 import-safety | `🔌️plugin/🧪️tests/🧪️folder-reload-route/🦀️.rs` line 622 | `document_loading_refusal` gets a new `importing` argument; this caller (compiled by `semio-plugin-tests-07-3`) is not updated | base code | `import-safety.landing.patch`: pass `false` |
| 18 image-refusal | `📝️registered-edit/🦀️.rs` (5 places) | `ShellSide` gets a field `pages`; literals not updated. **Fails alone, on base too** | base code | `image-refusal.landing.patch` |
| 18 image-refusal | `📄️natural-route/🦀️.rs` (8 places) | same field; literals added by step 3/8 lack it | steps 3, 8 | same file |
| 21 import-notice | `E/🏛️ShellHost/🧵️backbone-worker/🟦️.ts` | import `../../../🔌️PluginRuntime/…` is one level too high; every module that loads the worker fails to load | none (wrong path) | `import-notice.landing.patch`: `../../` |

The owner's `import-notice.patch` (rewritten 16:16) still has the wrong path. `IMPORT-SAFETY/land_a.py` applies the uncorrected step 3.

Checked and clean: relative imports and named imports across all TypeScript (no new unresolved; three broken ones on base are fixed), deleted files, duplicate object keys and JSON keys in changed files, Rust `#[path]`/`include!` paths, argument counts of the changed Rust functions with telling names, new struct fields. 27 files are changed by more than one step; all hunks apply.
Not checked: anything only a compiler sees (types, trait impls, non-exhaustive `match`, e.g. the new `PdfFault` variants), duplicate notice ids in Rust tables.

## New test failures (all in tests no patch updated; no test was changed or loosened)
| Test file | Tests | From step | Cause | Proof |
| --- | --- | --- | --- | --- |
| `R/🧪️tests/💾️natural-scope` | 16 | 6 folder-read-back | fake session has no `readBack.revision` | with `readBack: { revision: 0 }` added: 43/43 |
| `R/🧪️tests/📬️document-observer` | 1 | 6 folder-read-back | fake `readBack` has no `held` | with `held: vi.fn()`: 13/13 |
| `R/🧪️tests/💾️media-export-and-natural-files` | 1 | 9 import-lane | fake pump state has no `manifest` / `appIdByInstance` | with both added: 20/20 |
| `…/📤️turn-effects/🧪️tests/operation-start.test.ts` | 1 | 21 import-notice | fake session has no `postOperationFault` | with a no-op added: 3/3 |
| `R/🧪️tests/🗞️wgpu-typed-operation-reply` | 1 | 12 host-wgpu-faults | `observe()` now records acknowledgements after an `await`; the test does not await | with `await`: passes (1 other test fails on base already) |

For the last one the owner should decide: the guard against observing one turn twice is now also set after the `await`, so two overlapping `observe` calls could acknowledge a page twice. I did not check whether any caller overlaps them.

The proofs changed only a throwaway third clone.

## Suites
Which tests: every test file in a patch, every direct importer of a changed file and one hop further, tests inside changed modules, and the suites you named. **Not** the full import closure (4342 test files through barrel re-exports).
Runners: `bun test`, or vitest with the package config that lists the file. 13 files that import `vitest` but are in no config ran with `fallback.vitest.mts`. This is not `repo test-file`.
`base` was run for every file failing on `all`, every direct importer and every named suite (195 files). `all`: 438 files.
The corrected copies of steps 3 and 18 only touch Rust; they were added after the TypeScript runs, which used the corrected step 21.

Named suites all executed. Folder restore, write acknowledgement and facet fold run inside the worker's in-source suite (`👷️worker/🟦️.ts`, 23 → 24 pass); folder watch runs inside `📚️worker-law-suites` (103). No shim was needed.
`F` = `🧰️framework`, `OS` = `F/🛍️products/💻️os`, `R` = `OS/🔨️modules/📺️renderer/🧑‍🎨engine`, `E` = `R/🧱️elements`, `M` = `F/🔨️modules`. A folder path means its `🟦️.ts`.
The table lists every file that differs, fails, was changed or was named; the rest pass on `all`.

| Suite | base | all | class |
| --- | --- | --- | --- |
| `OS/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🧪️tests/operation-start.test.ts` | 3 pass | 2 pass, 1 fail | NEW (1) |
| `R/🧪️tests/💾️media-export-and-natural-files/` | 20 pass | 19 pass, 1 fail | NEW (1) |
| `R/🧪️tests/💾️natural-scope/ (tsx)` | 43 pass | 27 pass, 16 fail | NEW (16) |
| `R/🧪️tests/📬️document-observer/` | 13 pass | 12 pass, 1 fail | NEW (1) |
| `R/🧪️tests/🗞️wgpu-typed-operation-reply/` | 5 pass, 1 fail | 4 pass, 2 fail | NEW (1) |
| `E/🔌️PluginRuntime/📬️typed-result/fault-notices.test.ts` | 17 pass, 4 fail | 23 pass | fixed |
| `E/🔌️PluginRuntime/🔁️turn-settle/🧪️effect-handoff.test.ts` | 0 pass, 1 fail | 1 pass | fixed |
| `M/🎭️actor/🖼️wire-turn/🧵️spawned-job/🧾️job-events/🧪️tests/` | 1 pass, 1 fail | 2 pass | fixed |
| `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🪪️descriptor-and-instance-state/🧪️tests/assets.test.ts` | 0 pass, 1 fail | 1 pass | fixed |
| `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️job-ledger-bridge/🧪️tests/` | no load | 3 pass | fixed |
| `E/✏️TextEditor/🧪️tests/🪞️echo-pack/` | 6 pass, 1 fail | 6 pass, 1 fail | already there |
| `E/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/` | no load | no load | already there |
| `E/🏛️ShellHost/🔎️command-bar/🧪️tests/` | 2 pass, 1 fail | 2 pass, 1 fail | already there |
| `E/🏛️ShellHost/🧱️built-node-stores/window-heads.test.ts` | no load | no load | already there |
| `E/🔌️PluginRuntime/🖼️surface-refresh/projection.test.ts` | no load | no load | already there |
| `E/🔌️PluginRuntime/🧵️turn-dispatch/surface-view-receipts.test.ts` | no load | 0 run | not run |
| `E/🔌️PluginRuntime/🧺️handle-ui-intake/slice.test.ts` | no load | no load | already there |
| `E/🔌️PluginRuntime/🪝️wire-codec/surface-view.test.ts` | 0 pass, 1 fail | 0 run | not run |
| `E/🔌️PluginRuntime/🪝️wire-codec/wake.test.ts` | 0 pass, 1 fail | 0 pass, 1 fail | already there |
| `E/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/ (tsx)` | 9 pass, 1 fail | 9 pass, 1 fail | already there |
| `E/🛠️ShellHelpers/⏪️time-travel/🧪️tests/📐️geometry/ (tsx)` | 0 pass, 3 skip | 0 pass, 3 skip | already there |
| `E/🛠️ShellHelpers/⏪️time-travel/🧪️tests/📡️reprojection-status/ (tsx)` | 4 pass, 1 fail | 4 pass, 1 fail | already there |
| `E/🛠️ShellHelpers/🧪️tests/🎮️gpu-unavailable/ (tsx)` | 17 pass, 2 fail | 17 pass, 2 fail | already there |
| `F/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🎯️mutation-outcome/📐️merge-policy-law/🧪️tests/📐️merge-policy/` | 6 pass, 3 fail | 6 pass, 3 fail | already there |
| `M/🖱️ui/🧪️tests/♿️canvas-surface-labels/` | 0 pass, 1 fail | 0 pass, 1 fail | already there |
| `M/🖱️ui/🧱️elements/🐚️ShellScope/🧪️tests/🧩️component/ (tsx)` | 9 pass, 1 fail | 9 pass, 1 fail | already there |
| `M/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/ (tsx)` | 8 pass, 8 fail | 8 pass, 8 fail | already there |
| `M/🖱️ui/🧱️elements/🔽️Select/🧪️tests/🧩️component/🔶️mounts-listbox-options-only/ (tsx)` | 0 run | 0 run | not run |
| `M/🖱️ui/🧱️elements/🧪️NavbarExampleSelect/🧪️tests/ (tsx)` | 6 pass, 1 fail | 6 pass, 1 fail | already there |
| `OS/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🧪️tests/🧪️revision-refusal.test.ts` | 1 pass, 1 fail | 1 pass, 1 fail | already there |
| `OS/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/📥️original-replay.test.ts` | 0 pass, 2 fail | 0 pass, 2 fail | already there |
| `OS/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🟦️.test.ts` | 8 pass, 1 fail | 8 pass, 1 fail | already there |
| `OS/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🧪️tests/v25-witness-route.test.ts` | 1 pass, 3 fail | 1 pass, 3 fail | already there |
| `OS/🔨️modules/🏪️store/👷️worker/🪪️execution-lease/🧪️tests/capability.test.ts` | 1 pass, 1 fail | 1 pass, 1 fail | already there |
| `OS/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧪️tests/⏱️drive-yield-slice/` | no load | no load | already there |
| `OS/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧪️tests/` | 14 pass, 3 fail | 14 pass, 3 fail | already there |
| `OS/🔨️modules/🔌️plugin/📇️registry/🧪️tests/✅️catalog-complete/` | 11 pass, 2 fail | 11 pass, 2 fail | already there |
| `OS/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/` | no load | no load | already there |
| `OS/🧪️tests/📞️app-channel-client/🎛️composer-surface-and-outcome-streams/` | 0 run | 0 run | not run |
| `OS/🧪️tests/📞️app-channel-client/📨️command-and-document-archive-frames/` | 0 run | 0 run | not run |
| `OS/🧪️tests/📞️app-channel-client/🔌️local-interaction-wire-and-lifecycle/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🔔️directory-client-stream/🔶️round-trips-scoped-directory/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🔔️directory-client-stream/🔸️keeps-installed-service-status/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🧾️app-channel-codec/🔶️round-trips-app-typed/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🧾️app-channel-codec/🔸️tags-appframe-variant-per/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🧾️app-channel-codec/🟠️pins-app-channel-version/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🪪️document-backbone-worker-wire/🔶️admits-inference-opening-only/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🪪️document-backbone-worker-wire/🔹️acknowledged-status/` | 0 run | 0 run | not run |
| `OS/🧪️tests/🪪️document-backbone-worker-wire/🟠️preserves-complete-browser-ui/` | 0 run | 0 run | not run |
| `R/🧪️tests/⏱️wgpu-worker-step-budget/⏳️boot-step-budgets/` | 0 run | 0 run | not run |
| `R/🧪️tests/⏱️wgpu-worker-step-budget/🖼️asset-decode-and-presenter-wakes/` | 0 run | 0 run | not run |
| `R/🧪️tests/⏱️wgpu-worker-step-budget/🧵️worker-task-and-ingress/` | 0 run | 0 run | not run |
| `R/🧪️tests/♿️retained-toggle-semantics/ (tsx)` | 2 pass, 1 fail | 2 pass, 1 fail | already there |
| `R/🧪️tests/🎬️wgpu-browser-media/` | 23 pass, 2 fail | 23 pass, 2 fail | already there |
| `R/🧪️tests/🏭️registry-utilities/` | 51 pass, 1 fail | 51 pass, 1 fail | already there |
| `R/🧪️tests/💾️document-status/` | 2 pass, 2 fail | 2 pass, 2 fail | already there |
| `R/🧪️tests/💾️media-export-and-natural-files/original-media-source.test.ts` | no load | no load | already there |
| `R/🧪️tests/💾️media-export-and-natural-files/original-text-source.test.ts` | 0 pass, 3 fail | 0 pass, 3 fail | already there |
| `R/🧪️tests/📄️surface-document/` | 16 pass, 1 fail | 16 pass, 1 fail | already there |
| `R/🧪️tests/📖️procedural-descriptors/` | 14 pass, 3 fail | 14 pass, 3 fail | already there |
| `R/🧪️tests/📝️text-editor-host/🔸️framework-renderer-hosts/` | 0 run | 0 run | not run |
| `R/🧪️tests/📝️text-editor-host/🟠️renders-text-editor-host/` | no load | no load | already there |
| `R/🧪️tests/📡️actor-backbone/` | 10 pass, 1 fail | 10 pass, 1 fail | already there |
| `R/🧪️tests/📤️checked-media-export/` | 26 pass, 2 fail | 26 pass, 2 fail | already there |
| `R/🧪️tests/🔒️shell-option-locks/🎓️introduction-and-os-commands/` | 0 run | 0 run | not run |
| `R/🧪️tests/🔒️shell-option-locks/📚️example-offers-and-switching/` | 0 run | 0 run | not run |
| `R/🧪️tests/🔒️shell-option-locks/🔄️refresh-scopes-and-example-picker/` | 0 run | 0 run | not run |
| `R/🧪️tests/🔒️shell-option-locks/🔐️boot-locks-and-defaults/` | 0 run | 0 run | not run |
| `R/🧪️tests/🔒️shell-option-locks/🫧️leftover-overlay-scopes/` | 0 run | 0 run | not run |
| `R/🧪️tests/🔮️directory-and-hub-oracles/` | 1 pass, 3 fail | 1 pass, 3 fail | already there |
| `R/🧪️tests/🖱️world3d-interaction/ (tsx)` | 37 pass, 1 fail | 37 pass, 1 fail | already there |
| `R/🧪️tests/🗣️dialog-origin/` | 17 pass, 1 fail | 17 pass, 1 fail | already there |
| `R/🧪️tests/🚗️driver-editor/` | 2 pass, 1 fail | 2 pass, 1 fail | already there |
| `R/🧪️tests/🚪️program-retirement/🏛️host.tsx` | 3 pass, 3 fail | 3 pass, 3 fail | already there |
| `R/🧪️tests/🚪️program-retirement/🔁️callbacks.tsx` | 3 pass, 1 fail | 3 pass, 1 fail | already there |
| `R/🧪️tests/🛣️workflow-flow-routing/✅️auto-checkin-and-sync-status/` | 0 run | 0 run | not run |
| `R/🧪️tests/🛣️workflow-flow-routing/🌳️panel-body-and-tree-hosting/` | no load | no load | already there |
| `R/🧪️tests/🛣️workflow-flow-routing/🔗️catalogue-row-and-intent-channel/` | no load | no load | already there |
| `R/🧪️tests/🛣️workflow-flow-routing/🧲️catalogue-drag-and-suggestions/` | no load | no load | already there |
| `R/🧪️tests/🛰️framework-plugin-runtime/🔶️adaptpluginhandle-s-own-refreshui/` | 0 run | 0 run | not run |
| `R/🧪️tests/🛰️framework-plugin-runtime/🔸️applyuipatchtoretained/` | 0 run | 0 run | not run |
| `R/🧪️tests/🛰️framework-plugin-runtime/🟠️serializes-complete-multi-turn/` | 0 run | 0 run | not run |
| `R/🧪️tests/🛰️framework-plugin-runtime/🟢️adaptpluginhandle-exposes-setmergepolicy/` | 0 run | 0 run | not run |
| `R/🧪️tests/🧩️package-integration/` | 21 pass, 10 fail | 21 pass, 10 fail | already there |
| `R/🧪️tests/🪆️embedded-mount/` | 32 pass, 1 fail | 32 pass, 1 fail | already there |
| `R/🧪️tests/🪝️extension-invocation/` | 31 pass, 1 fail | 31 pass, 1 fail | already there |
| `R/🧪️tests/🪟️spawned-program-session/ (tsx)` | 57 pass, 2 fail | 57 pass, 2 fail | already there |
| `R/🧪️tests/🪶️surface-idle-frames/ (tsx)` | 2 pass, 1 fail | 2 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🏭️process/🧪️tests/🧭️dev-route/` | 1 pass, 2 fail | 1 pass, 2 fail | already there |
| `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/📦️packages/🟦️typescript/🧪️tests/🪶️sqlite/` | 0 pass, 2 fail | 0 pass, 2 fail | already there |
| `✏️s/🔌️plugins/📸️remodel/🧪️tests/🧭️dev-route/` | 1 pass, 2 fail | 1 pass, 2 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 10 pass, 1 fail | 10 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 17 pass, 1 fail | 17 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🧪️tests/🎛️history-inputs/` | 19 pass, 6 fail | 19 pass, 6 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 18 pass, 1 fail | 18 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 9 pass, 4 fail | 9 pass, 4 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/📦️public/` | no load | no load | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 5 pass, 37 fail | 5 pass, 37 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️branches/` | 0 run | 0 run | not run |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎞️animation/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 3 pass, 1 fail | 3 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 4 pass, 1 fail | 4 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 3 pass, 1 fail | 3 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 3 pass, 1 fail | 3 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔤️text/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 4 pass, 1 fail | 4 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔤️text/🚪️io/🪶️sqlite/📸️snapshot/🫴️receiving/🧪️tests/` | 2 pass, 1 fail | 2 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/` | 3 pass, 2 fail | 3 pass, 2 fail | already there |
| `✏️s/🔌️plugins/🧩️puzzle/🧪️tests/🚀️renderer-boot-variants/` | 0 pass, 1 fail | 0 pass, 1 fail | already there |
| `✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/` | 1 pass, 2 fail | 1 pass, 2 fail | already there |
| `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🎬️host-activation/` | 2 pass, 3 fail | 2 pass, 3 fail | already there |
| `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️integration/` | 5 pass, 5 fail | 5 pass, 5 fail | already there |
| `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🪟️scoped-s/🟦️.test.ts` | 1 pass, 1 fail | 1 pass, 1 fail | already there |
| `✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/🚀️renderer-boot-variants/` | 0 pass, 1 fail | 0 pass, 1 fail | already there |
| `🧪️tests/🧪️diff-only-law-gate/` | 78 pass, 5 fail | 78 pass, 5 fail | already there |
| `E/🏛️ShellHost/⚡️host-effects/document-load-wiring.test.ts` | 1 pass | 1 pass | same |
| `E/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/host-outcome.test.ts` | 5 pass | 5 pass | same |
| `E/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🫱️shared-replacement/🧪️tests/` | 15 pass | 15 pass | same |
| `E/🏛️ShellHost/🔒️identity-document-ports/🧪️tests/📬️remote-delivery/ (tsx)` | absent | 20 pass | new test, passes |
| `E/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/⏳️archive-wait/🧪️tests/` | absent | 5 pass | new test, passes |
| `E/🔌️PluginRuntime/📬️typed-result/fault-routing.test.ts` | absent | 6 pass | new test, passes |
| `E/🔌️PluginRuntime/🚚️handle-turn-drive/job-handoff.test.ts` | absent | 5 pass | new test, passes |
| `E/🔌️PluginRuntime/🚚️handle-turn-drive/natural-source-gap.test.ts` | absent | 31 pass | new test, passes |
| `E/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-refusal.test.ts` | absent | 12 pass | new test, passes |
| `F/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🎯️mutation-outcome/🧪️diff-only-law/🧪️tests/🧪️diff-only/` | 24 pass | 24 pass | same |
| `OS/🔨️modules/🏪️store/👷️worker/` | 23 pass | 24 pass | same |
| `OS/🔨️modules/🏪️store/👷️worker/🧪️tests/📬️remote-delivery/` | absent | 17 pass | new test, passes |
| `OS/🔨️modules/🏪️store/👷️worker/🧪️tests/📬️remote-delivery/🪟️unconfirmed/` | absent | 6 pass | new test, passes |
| `OS/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/operation-fault-route.test.ts` | absent | 5 pass | new test, passes |
| `OS/🧪️tests/📚️worker-law-suites/` | 103 pass | 103 pass | same |
| `OS/🧪️tests/🧪️attached-document-replacement/` | 4 pass | 4 pass | same |
| `OS/🧪️tests/🧪️folder-archive-persistence/` | 3 pass | 3 pass | same |
| `OS/🧪️tests/🧪️folder-read-back/` | 5 pass | 8 pass | same |
| `OS/🧪️tests/🧾️app-channel-codec/` | 96 pass | 96 pass | same |
| `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🧪️tests/` | 34 pass | 34 pass | same |
| `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧵️shard-and-actor-calls/job-arrivals.test.ts` | absent | 3 pass | new test, passes |
| `R/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/fault-routing.test.ts` | absent | 6 pass | new test, passes |
| `R/🧪️tests/📂️picked-file-opening/` | 49 pass | 49 pass | same |
| `R/🧪️tests/📂️picked-file-opening/🌊️flow.ts` | 25 pass | 25 pass | same |
| `R/🧪️tests/🗃️catalog-recorder/ (tsx)` | 6 pass | 6 pass | same |
| `R/🧪️tests/🛬️picked-files/` | 8 pass | 8 pass | same |
| `🧪️tests/🧪️diff-only-law-gate/🫧️lanes/` | 4 pass | 4 pass | same |

Why files do not pass on `all` (first matching sign in the log):

- assertion: 45
- other error: 45
- new failure: 5
- a file outside the copy or a built file is missing: 4
- Playwright or browser missing: 4
- wasm or generated build output missing: 2
- needs a launcher or provider variable: 2
- sandbox path too deep for the copy: 1

all: 438 files {'pass': 330, 'fail': 79, 'not-run': 29}; tests {'pass': 4405, 'fail': 178, 'skip': 5}

base: 195 files {'fail': 82, 'pass': 86, 'not-run': 27}; tests {'fail': 166, 'pass': 2061, 'skip': 3}
files that load on neither side: 12
tests that are new in files also run on base: 9; passing tests that vanish: none
files only on base: []
selected but not runnable alone (register or helper modules): 75

**Read the "already there" rows with care.** They fail the same test names on both sides, but many fail for reasons of this set-up (no build output, no Playwright browser, no DOM under the chosen runner, deep scratch path). The 12 files that load on neither side prove nothing. 29 files ran 0 tests (register-only parts of other suites) and count as not run. The `diff-only-law-gate` failures include files the copy does not hold (`♻️mit-bestand`).

## Rust tests touched (not run)

- step 3: `🔬️unit/📄️natural-route`, `🧪️tests/🧪️folder-reload-route`
- step 4: `🔬️unit/📄️natural-route`
- step 7: `🔬️quick/📡️hub-relay-and-workspace-guards`, `🧪️tests/🔬️quick`, `🧪️tests/🌐️document-socket-reactor`, `🧪️tests/🔬️backbone-parity`, `🧪️tests/🔬️document-echo-suppression`, `🧪️tests/🔬️event-delivery`, `🔬️unit/♻️rebootstrap-supersession-refusal-and-presence-corpus-laws`, `🔬️unit/🎭️native-actor-tests-module`, `🎭️native-actor-tests-module/🧰️wait-helpers-and-folder-external-edit`, `🔬️unit/💾️folder-storage-round-trips`, `🔬️unit/🕸️hostile-binding-heartbeat-and-wire-fixtures`, `🔬️unit/🤝️hub-hello-bootstrap-and-receive-laws`, `🧪️tests/🔬️unit`
- step 8: `🔬️unit/📄️natural-route`
- step 14: `🔬️wgpu-shell-chrome-parity/🎯️focus-window-of-kind`
- step 15: `🧪️tests/🧪️wgpu-fault-notices`, `🧪️wgpu-time-travel/🪟️reveal-indicator-and-refusals`
- step 18: `🔬️unit/🧰️harness`, `🔬️unit/📝️registered-edit`, `🔬️unit/📄️natural-route`, `🔬️unit/📝️registered-edit`
- step 20: `🔬️unit/🧩️content-operations`
- step 21: `🧪️tests/🧪️wgpu-fault-notices`, `🔬️unit/📝️registered-edit`
- step 22: `🔬️unit/📝️registered-edit`, `🧪️tests/🧪️wgpu-fault-notices`

## Steps: owner, size, crates, commands
`T` = ticket folder. Short crate names: `pdf:` = `semio-s-artifact-stdio-pdf-`, `plugin-` = `semio-plugin-`, `wgpu` = `semio-renderer-wgpu`. Files counts include the hunks added by corrected copies. Crates are those that hold a changed `.rs` file (found by following `mod`/`#[path]`), not their dependents.

| # | Patch | Owner | Files | Crates touched | Compile | Test |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | host-fault-effect | host lane (HOST-SUITES) | 8 | 0 | sh "$T/gate-run.sh" ts-typecheck-host sh "$T/HOST-SUITES/typecheck-host.sh"  (after landing) | missing (owner ran "every suite in the five host folders", no command line) |
| 2 | small-fuel | large files, package A | 3 | 2: plugin-decl-surface, plugin-instance-stores | a-route | a-route (`media_route_opens_a_pdf_under_every_small_turn_fuel`); no command names its 2 crates |
| 3 | import-safety (corrected copy) | large files, package A | 46 | 20: framework-manifest-actions, framework-schema-projection, os-store-backbone, plugin-instance-app, plugin-instance-commands, plugin-instance-construction, plugin-instance-dispatch, plugin-instance-docs, plugin-instance-docs-envelope, plugin-instance-jobs, plugin-instance-members, plugin-instance-typed-ops, plugin-reactor-app, plugin-reactor-surfaces, plugin-reactor-turn, plugin-runtime-ops, plugin-runtime-ops-document, plugin-runtime-ops-raw-media, plugin-tests-07-3, pdf:pdf17-natural-route-tests | A block | A block; `bun test` on `…/🔸️open-document/⏳️archive-wait`; `repo run @semio-tech/framework-rs:generate` (compiles). No command for `semio-plugin-tests-07-3`: missing |
| 4 | view-only-pdf | large files, package A | 3 | 2: pdf:page-editor-view, pdf:pdf17-natural-route-tests | A block | missing for `pdf17` page-editor-view |
| 5 | remote-delivery | A2 (REMOTE-DELIVERY) | 20 | 0 | missing | missing (README lists runs on copies only; says `ts-typecheck` not run) |
| 6 | folder-read-back | A2 (REMOTE-DELIVERY) | 14 | 0 | missing | missing |
| 7 | rust-delivery | Rust delivery lane | 43 | 14: os-mcp, os-mcp-routing, os-mcp-workspace, os-store-sync, os-store-sync-native, os-store-sync-tests-1, os-store-sync-wasm, wgpu-native-probe, wgpu-program-bridge, wgpu-program-exchange, wgpu-shell-chrome-state, wgpu-shell-pointer, wgpu-shell-sync, wgpu-shell-vocab | stated | stated |
| 8 | receipt-race | large files, package B | 5 | 3: plugin-reactor-turn, plugin-runtime-ops-raw-media, pdf:pdf17-natural-route-tests | `sh ./native-cargo.sh check -p semio-plugin-runtime-ops-raw-media` (stated without the gate; gate form missing) | `sh ./native-cargo.sh test -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -- natural_file_route natural_source_route` (same remark); also covered by a-route |
| 9 | import-lane | large files, package B | 6 | 0 | missing | missing (README: pinned bun, one file at a time) |
| 10 | host-wgpu-jobs | host lane | 8 | 0 | sh "$T/gate-run.sh" ts-typecheck-host sh "$T/HOST-SUITES/typecheck-host.sh" | missing |
| 11 | remove-surface-view | host lane | 6 | 0 | sh "$T/gate-run.sh" ts-typecheck-host sh "$T/HOST-SUITES/typecheck-host.sh" | missing (only deletions) |
| 12 | host-wgpu-faults | host lane | 7 | 0 | sh "$T/gate-run.sh" ts-typecheck-host sh "$T/HOST-SUITES/typecheck-host.sh" | missing |
| 13 | host-bridge-suites | host lane | 4 | 0 | sh "$T/gate-run.sh" ts-typecheck-host sh "$T/HOST-SUITES/typecheck-host.sh" | `bun test` on `…/🧾️job-ledger-bridge/🧪️tests` |
| 14 | wgpu-device-layout-seed.py | layout script (the script says: only once the launch agent has served the editor) | 5 | 5: wgpu-dock, wgpu-shell-actions, wgpu-shell-dock, wgpu-shell-session, wgpu-shell-tests-chrome-3 | missing | missing (its law is in `…-shell-tests-chrome-3`) |
| 15 | wgpu-rust-refusal-notice | host lane | 5 | 5: wgpu-program-bridge, wgpu-shell-frame-pumps, wgpu-shell-prefs, wgpu-shell-tests-chrome-6, wgpu-shell-tests-docs-1 | rs-native | rs-notice |
| 16 | wgpu-rust-job-tasks | host lane | 10 | 6: plugin-host-shard, plugin-job-ledger, wgpu, wgpu-host-base, wgpu-shell-actions, wgpu-shell-doc-open | rs-native, rs-wasm | rs-jobs; `bun test` on `…/🧾️job-ledger-bridge/🧪️tests` |
| 17 | remove-orphan-operation-publications | host lane | 1 | 0 | not needed | not needed |
| 18 | image-refusal (corrected copy) | PDF editor | 14 | 4: pdf:editor-document, pdf:pdf17-editor-test-harness, pdf:pdf17-natural-route-tests, pdf:pdf17-registered-edit-tests | missing (only a name) | gate run `picker-jpeg6` (`pdf17-registered-edit-tests`): command line missing; `sh "$T/editor-build-loop.sh"` |
| 19 | original-media-refusal | PDF editor | 5 | 0 | host TS typecheck (command for these folders missing) | missing |
| 20 | copied-word-gaps | PDF editor | 3 | 2: pdf:page-editor-interaction, pdf:page-editor-tests | `sh "$T/editor-build-loop.sh"` | same; `word-gaps-mupdf.py` (already run by the owner) |
| 21 | import-notice (corrected copy) | PDF editor | 19 | 10: plugin-decl-app, wgpu-media-transfer, wgpu-program-bridge, wgpu-shell-chrome-state, wgpu-shell-doc-open, wgpu-shell-prefs, wgpu-shell-state, wgpu-shell-tests-chrome-6, wgpu-shell-window-actions, pdf:pdf17-registered-edit-tests | missing | wgpu `wgpu-fault-notices`: command line missing; TS typecheck: missing |
| 22 | accepted-types | PDF editor | 12 | 5: wgpu-shell-doc-open, wgpu-shell-tests-chrome-6, wgpu-shell-window-actions, pdf:editor-document, pdf:pdf17-registered-edit-tests | missing | as 18 and 21: missing |

### A block (steps 1 to 4, `IMPORT-SAFETY/LANDING.md`; the owner wrote them without `CARGO_GATE_PRIORITY`)
```sh
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" a-manifest test --lib --no-fail-fast --manifest-path 🧰️framework/Cargo.toml -p semio-framework-manifest-actions
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" a-port test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-backbone
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" a-route test --lib --no-fail-fast --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -- natural_file_route natural_source_route media_route_opens --nocapture
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" a-rest test --lib --no-fail-fast --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-pdf17-save-route-tests -p semio-s-artifact-stdio-pdf-mut-family-11 -- component::controlled registered_pdf_over_the_output_ceiling
```
### Step 7 (`RUST-DELIVERY/README.md`, as stated)
```sh
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-sync test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync -p semio-os-store-sync-native -p semio-os-store-sync-tests-1
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-sync-2 test --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-sync-tests-2
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-mcp test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-mcp -p semio-os-mcp-workspace
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-shell check --all-targets --manifest-path Cargo.toml -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-shell-sync -p semio-renderer-wgpu-shell-chrome-state -p semio-renderer-wgpu-native-probe
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" delivery-wasm check --manifest-path Cargo.toml --target wasm32-unknown-unknown -p semio-os-store-sync-wasm -p semio-renderer-wgpu-program-bridge
```
### Steps 15 and 16 (`TYPESCRIPT-SUITES-2026-12-23.md`, "Tenth round"; written there without the priority)
```sh
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" rs-jobs test --manifest-path 🧰️framework/Cargo.toml -p semio-plugin-host-shard --test spawned_job_event_replay
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" rs-notice test --lib --no-fail-fast --manifest-path 🧰️framework/Cargo.toml -p semio-renderer-wgpu-shell-tests-chrome-6 -p semio-renderer-wgpu-shell-tests-docs-1 -- published_refusal the_funnel_tells every_corpus_refusal operation_publication
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" rs-native test --lib --no-run --manifest-path 🧰️framework/Cargo.toml -p semio-renderer-wgpu
CARGO_GATE_PRIORITY=5 sh "$T/cargo-gate.sh" rs-wasm build --manifest-path 🧰️framework/Cargo.toml -p semio-renderer-wgpu --lib --target wasm32-unknown-unknown
```
I did not check that the packages and manifest paths in any of these commands resolve.

## Not run, not verified
- No cargo, rustc, wasm, `repo` build or test, `tsc`. No test tried to reach them (they were replaced by failing stubs).
- TypeScript tests further than two imports from a changed file.
- The running app, a browser, a real hub or folder.
- Patches that appeared during the rehearsal and are not in your order (`IMAGE-SIZE-LIMIT/*`), and `IMAGE-DROP-PASTE`.

## Safety note: the shared dependency cache
The root `node_modules` of the live tree and 313 nested ones are links into `~/Library/Caches/semio/state/3f08bbea/…`. The copies hold real clones of them; no link in a copy leaves it (checked by `rehearse.py` on every build). I wrote nothing through such a link: every write is refused unless its folder resolves inside the working area. No entry under `…/b/d/m/j/*/node_modules` points into the scratchpad or `/private/tmp` (checked read-only).
During the session four cache entries did change, at 16:01:55 to 16:02:14: the folder itself and the links `semio-framework-canvas`, `-2d`, `-pixels`, which point absolutely into the live tree. My script writes only relative links, so something else rewrote them.
