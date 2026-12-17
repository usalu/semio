# Lost update audit 2026-12-15 05:33-05:50

Reference rules: pre-incident clean copies are `~/.lv/o/3f08/s/source-bf30dda1` files whose mtime is before 05:28 (only schema-catalog.md is later), `~/.lv/o/3f08/s/repo` (Dec 13) and `git HEAD`. Merges are 3-way (base = closest of HEAD/repo/ce8, ours = live, theirs = src). Checks after the restore: relative TS imports dangling 10 -> 5, all 5490 Cargo path dependencies resolve with matching package names, no missing `#[path]` targets, `repo test-file` on the turn-result test passes (4/4). No cargo was run.

## Summary

- 131 listed files: 68 restored, 38 legitimate or no loss, 25 unclear.
- Widened scan (mtime 05:28-05:52, 879 files): 46 further files whose live content is byte-identical to `git HEAD` and the Dec 13 st-agent copies while `repo`/src differ. 45 restored (40 from `repo`, 5 from src); 1 (dashboard README) already equals `repo`.
- The widened scan also lists ~100 files where `repo`/src have lines missing from live (list was heuristic and noisy because later legitimate edits change lines); not touched, see the end.
- Displaced pre-restore live versions remain available in `~/.lv/o/3f08/s/main` and `~/.lv/o/3f08/c/bd42f7deae69`.

## Unrecoverable (symbols imported by live code but present in no snapshot)

- `verifyRetainedFactoryGroupV1` (plugin build driver-stages)
- `signedOriginalMediaAck` (store worker original-media)
- `hostCancellationAdmissions` (PluginRuntime typed-result)
- `nxAuthorizerCapturedStructureV1` (bootstrap authorizers)
- `completeWgpuDownload`/`retireWgpuDownloads`/`subscribeWgpuDownloads`/`takeWgpuDownloads` resolved after merge of the wgpu bridge (no longer dangling), but their original text was never snapshotted; check behaviour.
These were written between 05:25 and the incident and exist only in the owning agents context.

## The 131 files

| # | class | file | note |
|---|---|---|---|
| 0 | a restored | `🧰️framework/Cargo.toml` | live members kept; 8 flow-split members re-added (errors, domain-plans, clusters, widget-size, evaluation, preview, ports, wasm evaluation); capacity-decision and replica gate/model members deliberately not re-added |
| 1 | a restored | `🌎️hub/Cargo.lock` |  |
| 2 | a restored | `✏️s/Cargo.lock` |  |
| 3 | a restored | `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock` |  |
| 4 | a restored | `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock` |  |
| 5 | a restored | `✏️s/🧑‍💻dev/📐️cad/Cargo.lock` |  |
| 6 | a restored | `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock` |  |
| 7 | a restored | `✏️s/🧑‍💻dev/💡️services/Cargo.lock` |  |
| 8 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/Cargo.lock` |  |
| 9 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️schema-catalog.json` | generated catalog, live is the later regeneration after the mutation renames; kept |
| 10 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📓️schema-catalog.md` | same as 9 |
| 11 | a restored | `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts` |  |
| 12 | a restored | `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts` |  |
| 13 | a restored | `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock` |  |
| 14 | a restored | `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` |  |
| 15 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 16 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪂️horizon/🦀️.rs` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 17 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 18 | b legitimate / no loss | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` |  |
| 19 | c unclear | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` | admission cluster: live and src each carry a different tempfail design (stall runs vs queue progress); needs owner |
| 20 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` |  |
| 21 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` |  |
| 22 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs` |  |
| 23 | b legitimate / no loss | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` | merged; conflict hunks kept live (factory roster feature); verifyRetainedFactoryGroupV1 still missing everywhere |
| 24 | b legitimate / no loss | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📣️macros/🌱️wp1-window/🦀️.rs` | merged; conflict hunk kept live |
| 25 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧩️actor-wire-helpers/🟦️.ts` |  |
| 26 | a restored | `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` |  |
| 27 | a restored | `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` |  |
| 28 | a restored | `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock` |  |
| 29 | b legitimate (src lock not closer to the live manifests) | `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` |  |
| 30 | a restored | `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock` |  |
| 31 | b legitimate (src lock not closer to the live manifests) | `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock` |  |
| 32 | a restored | `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock` |  |
| 33 | a restored | `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock` |  |
| 34 | b legitimate / no loss | `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml` |  |
| 35 | a restored | `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` |  |
| 36 | a restored | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock` |  |
| 37 | a restored | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock` |  |
| 38 | a restored | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/Cargo.lock` |  |
| 39 | a restored | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock` |  |
| 40 | a restored | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/Cargo.lock` |  |
| 41 | a restored | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock` |  |
| 42 | a restored | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/Cargo.lock` |  |
| 43 | a restored | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock` |  |
| 44 | a restored | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` |  |
| 45 | a restored | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` |  |
| 46 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` |  |
| 47 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` |  |
| 48 | a restored | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock` |  |
| 49 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` |  |
| 50 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` |  |
| 51 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` |  |
| 52 | a restored | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` |  |
| 53 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` |  |
| 54 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.lock` | live lock is a smaller regenerated lock; src lock is further from the live Cargo.toml graph; kept |
| 55 | b legitimate / no loss | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` |  |
| 56 | a restored | `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock` |  |
| 57 | b legitimate / no loss | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` |  |
| 58 | b legitimate / no loss | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` |  |
| 59 | b legitimate (src lock not closer to the live manifests) | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock` |  |
| 60 | a restored | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` | conflict hunk resolved to src (identical lock text) |
| 61 | b legitimate / no loss | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` |  |
| 62 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧬️schema/🔣️.json` |  |
| 63 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🆕️created-first.ts` | new file, no older copy |
| 64 | b legitimate / no loss | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock` |  |
| 65 | b legitimate / no loss | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml` |  |
| 66 | b legitimate / no loss | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock` |  |
| 67 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🤖️journey-driver/🧭️journeys/🦀️.rs` |  |
| 68 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 69 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🛤️light-lane/🦀️.rs` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 70 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 71 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪁️backfill-horizon/🦀️.rs` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 72 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 73 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔮️sqlite/🟦️.ts` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 74 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧬️rule-enum/🟦️.ts` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 75 | c unclear | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` | same cluster as 19 |
| 76 | b legitimate / no loss | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🦀️cargo/🟦️.ts` |  |
| 77 | c unclear | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 78 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🩹️ui-patch-reconciliation/🟦️.ts` |  |
| 79 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🟦️.ts` | merged; conflict hunk resolved to src (originalMedia transfer) |
| 80 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🟦️.ts` | merged; signedOriginalMediaAck still missing everywhere |
| 81 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🟦️.ts` |  |
| 82 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️package-integration/🟦️.ts` |  |
| 83 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts` |  |
| 84 | c unclear | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 85 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts` |  |
| 86 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🪦️dropped-keys/🟦️.ts` | new file, no older copy |
| 87 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` |  |
| 88 | c unclear | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 89 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧊️volume/🟦️.ts` |  |
| 90 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🔣️.json` |  |
| 91 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts` |  |
| 92 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/📦️packages/🦀️rust/Cargo.toml` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 93 | c unclear | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/🦀️.rs` | host-capacity decision: live is the pre-split monolith plus new ladder/cold-start work, src has the Dec 14 crate split; both lineages needed, not mergeable without cargo |
| 94 | b legitimate / no loss | `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/☣️retry-after-tracked-failure/🟦️.ts` |  |
| 95 | a restored | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts` |  |
| 96 | c unclear | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 97 | c unclear | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml` | same cluster as 19 (schema hash) |
| 98 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs` |  |
| 99 | b legitimate / no loss | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧪️tests/hydration-progress.test.ts` | new file, no older copy |
| 100 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts` | merged; hostCancellationAdmissions still missing everywhere |
| 101 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚙️engine/📦️packages/🦀️rust/Cargo.toml` | live is the legitimate replica engine split (engine-gate/base/persist/sets/follow); src gate/model deps are superseded; kept |
| 102 | c unclear | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 103 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts` | merged, conflict resolved to src; nxAuthorizerCapturedStructureV1 still missing everywhere |
| 104 | c unclear | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 105 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧬️schema/🔣️.json` |  |
| 106 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏭️generated-inputs/🧪️tests/🟦️.test.ts` |  |
| 107 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json` |  |
| 108 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🏃️local/🧪️tests/🟦️.ts` |  |
| 109 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🧪️tests/🟦️.ts` |  |
| 110 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs` |  |
| 111 | c unclear | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🧪️tests/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 112 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` |  |
| 113 | b legitimate / no loss | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧪️tests/🪙️fold-law/🦀️.rs` | new file, no older copy |
| 114 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts` | merged; complete/retire/take/subscribeWgpuDownload were never in a snapshot |
| 115 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/💽️recovery/🟦️.ts` |  |
| 116 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json` |  |
| 117 | c unclear | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🧪️tests/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 118 | a restored | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔁️refused-unit/🟦️.ts` |  |
| 119 | b legitimate / no loss | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json` |  |
| 120 | a restored | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🥾️boot/🩹️recovery/🩺️heal/🟦️.ts` |  |
| 121 | b legitimate / no loss | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧪️tests/🧫️fixtures/📈️hydration-progress/🔣️.schema.json` | new file, no older copy |
| 122 | b legitimate / no loss | `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧪️tests/🧫️fixtures/📈️hydration-progress/🔣️.json` | new file, no older copy |
| 123 | b legitimate / no loss | `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.json` |  |
| 124 | a restored | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts` |  |
| 125 | c unclear | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |
| 126 | a restored | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🗼️tower-stack/🦀️.rs` |  |
| 127 | a restored | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧱️wall-roof-facade-strip/🦀️.rs` |  |
| 128 | a restored | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🚪️two-room-corridor/🦀️.rs` |  |
| 129 | a restored | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json` |  |
| 130 | c unclear | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts` | conflict: both live and src have unique hunks that dependent code needs; left live, src copy kept in ~/.lv/o/3f08/s/source-bf30dda1 |

## Further exact reverts (live == HEAD == st-agent copy)

| source | file |
|---|---|
| repo | `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts` |
| none | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/README.md` |
| repo | `🧰️framework/🔨️modules/🧵️job/🏭️construction/🧪️tests/🦀️.rs` |
| repo | `🧰️framework/🔨️modules/🧵️job/📬️outcome/📮️return/🦀️.rs` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🕸️dependencies/🟨️.mjs` |
| repo | `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🧪️tests/🔣️.json` |
| repo | `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🧪️tests/🧬️.json` |
| repo | `🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🧪️tests/🦀️.rs` |
| repo | `🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/🎟️source/🦀️.rs` |
| repo | `🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️source/🏠️native/🦀️.rs` |
| repo | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/📦️packages/🦀️rust/Cargo.toml` |
| repo | `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧪️tests/💾️durable/🟦️.ts` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs` |
| src | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️producer/🦀️.rs` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🦀️.rs` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/📋️slice-report/🟨️.mjs` |
| src | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🧱️components/🦀️.rs` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🔒️close-ladder/🦀️.rs` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📦️packages/🦀️rust/Cargo.toml` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️producer/🧪️tests/🦀️.rs` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/📨️emission/🦀️.rs` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/♻️retirement/🦀️.rs` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🪞️parser-projection/📐️type-render/🟦️.ts` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/📐️type-render/🦀️.rs` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🎚️machine/🟦️.ts` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/📋️slice-report/🧬️schema/🔣️.json` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🧯️failure/🟦️.ts` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/♻️retirement/🌱️birth/🦀️.rs` |
| repo | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📤️producer/🧪️tests/🧫️fixtures/🔣️.json` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🎚️machine/🧪️tests/🐍️.py` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🎚️machine/🧪️tests/🟦️.ts` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🎚️machine/🧬️schema/🔣️.json` |
| src | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🧪️tests/🟦️.ts` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/📋️slice-report/🧪️tests/🧭️inventory-progress/🟦️.ts` |
| src | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json` |
| repo | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs` |
| src | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts` |
| repo | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🧪️tests/♻️reclaim/🟦️.ts` |
| repo | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏭️silos-tanks/🦀️.rs` |
| repo | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎲️demo-cases/🦀️.rs` |
| repo | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏭️silos-tanks-tank/🦀️.rs` |
| repo | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs` |
| repo | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` |
