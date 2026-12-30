# The 37 returned files, judged (22 Dec, read-only)

HEAD `f7277870b18` (22 Dec 03:05). Result: 3 restore, 28 intended, 6 unclear. Nothing compiled or run.

A "return" here is measured against HEAD. In most rows the tree is right: either HEAD lost something (95907161be5 and older) or today's work removed code that older versions did not have. Judgement rests on the diff, on whether the removed names still have readers, and on the save time; save times are the last write, not proof of who removed what.

## Patches
`restore/*.patch` brings the file to its HEAD content; `git apply` from the root. All three are ticket files.

## Write bursts (file save times)
| When | Files of this list | Reading |
| --- | --- | --- |
| 12-19 11:54 to 11:58 | 2, 5, 6, 11 (1,622 files written in those four minutes) | A mass write. Rows 5, 6, 11 hold content older than commits of 12-15 to 12-17: one publish from a tree that had never received them. |
| 12-22 05:45:13 to 05:45:20 | 13, 14, 18, 34, 35 (380 files in 15 s) | One publish. Worker status lacks the 12-21 deferred start: written on an older base. |
| 12-22 07:38, 08:01, 09:08, 12:23 to 12:33 | the other removals | Coherent changes across related files: work, not sync. |

No row is in `.cache/f/lost/stale-writes.jsonl` of this machine, so the replica did not flag any of them here.

## Table
"Lost / new" counts lines: HEAD lines missing today / lines not in HEAD.

| # | File | Kind | Lost / new | Lost lines added by | Saved | Verdict | What and why |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS/result-grf2.md` | exact | 17 / 0 | 95907161 12-17 04:24 | 12-19 13:04 | **restore** | Section "Round 17 (GRF2)" and the two after it, a ticket report. Nothing replaced it. |
| 1 | `📚️library/🏗️build/🗂️queries/🏭️catalogues/🦀️.rs` | exact | 13 / 0 | a4148354 12-17 21:11, c7d39e7d 12-04 10:51 | 12-22 07:38 | **intended** | Generator of `local_native_query`. Today `localNative` became `nativeRead` (catalogues, door JSON and schema, query-route.json, same second). `🚪️door/🧪️tests` still reads `localNativeQueries`: the test lags. |
| 2 | `🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🦀️.rs` | exact | 7 / 11 | 95907161 12-17 04:24 | 12-19 11:54 | **intended** | HEAD is the lossy side (95907161be5 dropped the change-solver rows); the tree has them again. |
| 3 | `📚️library/🔍️discovery/🐹️go-layout/🧪️tests/🟦️.ts` | exact | 7 / 0 | 934560b5 12-14 01:38 | 12-22 12:29 | **intended** | A test of the Go MCP ticket resource, whose folder no longer exists. |
| 4 | `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🧬️schema/💡️inferences/🦀️.rs` | exact | 5 / 5 | 4f04c7f3 11-04 15:18 | 12-22 04:22 | **intended** | Ids `stdio.semio.inference` became `s.stdio.semio.inference`, as every other subset spells them. HEAD had the old form since 11-04. |
| 5 | `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🐕️animals/red-squirrel/🔣️.json` | exact | 266 / 70 | 95907161 12-17 04:24, 5db034ff 11-20 17:40 | 12-19 11:56 | **unclear** | Red squirrel at 1:200 and 1:500 is "unavailable" again; HEAD (95907161be5) authored both. My earlier sweep called the authored form newer. The same burst regenerated other animals, and small animals are "unavailable" by rule elsewhere. Staffage author decides. |
| 6 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-views-history.ts` | partial | 152 / 8 | 95907161 12-17 04:24, 4f7062f9 11-28 02:18 | 12-19 11:56 | **restore** | Browser steps that add and remove a Details subject and check the saved PDF (ticket input script). The helper they import exists. |
| 7 | `📚️library/🏗️build/🩺️preflight/🧬️schema/🔣️.json` | partial | 102 / 6 | c7d39e7d 12-04 10:51, 0b2d54d0 11-07 02:20 | 12-22 12:23 | **intended** | Definitions of the TypeScript preflight worker, removed today with `📡️worker` (deleted in the same tree). |
| 8 | `📚️library/🏗️build/🩺️preflight/🧫️fixtures/🔣️.json` | partial | 76 / 0 | 0454b0b6 11-05 09:51, fd14da55 10-20 01:24 | 12-22 12:23 | **intended** | Cases of the same removed worker and probes. |
| 9 | `📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🟦️.ts` | partial | 70 / 20 | eb2e735f 12-18 07:06, 0aa75758 12-11 13:12 | 12-22 04:14 | **intended** | The agent command block moved to `🪞️agent-shell-state/🪝️port`, which uses the same helpers. |
| 10 | `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📦️artifacts/🟦️.ts` | partial | 45 / 68 | f7277870 12-22 03:05, cb12bded 12-20 04:04 | 12-22 09:30 | **intended** | Rewritten: publishing moved to `📤️publication`; more lines added than lost. |
| 11 | `🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/🦀️.rs` | partial | 34 / 23 | a4148354 12-17 21:11 | 12-19 11:56 | **unclear** | Two viewer tests (raster framing, admission). Their `include_str!` files were never committed and do not exist, so HEAD cannot compile them; the functions under test exist. Draw owner: add the fixtures or leave them out. |
| 12 | `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🧬️schema/🔣️.json` | partial | 32 / 0 | d9a463a0 12-21 00:17, 1495e8af 12-19 03:52 | 12-22 10:41 | **intended** | HEAD had the key `Holders` twice; the first copy is gone. |
| 13 | `🤝️shared-worktree/👷️worker-status/🧪️linux-lifecycle.test.ts` | partial | 42 / 102 | d9a463a0 12-21 00:17, a4148354 12-17 21:11 | 12-22 05:45 | **unclear** | Parallel versions of the worker status. The later save has the new life unit but not the deferred start added by d9a463a0f42 (12-21): `WorkerStatusInstallReadinessV1`, `pendingStart`, `--no-block` exist nowhere today. A trial three-way merge conflicts (1 conflict); needs its author. |
| 14 | `🤝️shared-worktree/👷️worker-status/🧪️lifecycle.test.ts` | partial | 62 / 176 | f7277870 12-22 03:05, d9a463a0 12-21 00:17 | 12-22 05:45 | **unclear** | Parallel versions of the worker status. The later save has the new life unit but not the deferred start added by d9a463a0f42 (12-21): `WorkerStatusInstallReadinessV1`, `pendingStart`, `--no-block` exist nowhere today. A trial three-way merge conflicts (7 conflicts); needs its author. |
| 15 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/describe-component.py` | partial | 27 / 7 | a4148354 12-17 21:11 | 12-17 18:21 | **restore** | Output-path limit, `--model-environment`, `--output-directory`, `--require-prepared-actor` (ticket input script). The tree never received a4148354808. |
| 16 | `🖨️tectonic-template-compilation/🔧️toolchain/🧬️schema/🔣️.json` | partial | 26 / 4 | 96fec9c8 12-07 12:53 | 12-22 09:08 | **intended** | Print verification custody removed today in schema and verify tool together; no reader left. |
| 17 | `📚️library/🏗️build/🩺️preflight/🧪️tests/🟦️.ts` | partial | 40 / 25 | c7d39e7d 12-04 10:51, 0454b0b6 11-05 09:51 | 12-22 12:28 | **intended** | Preflight tests rewritten today (Python oracle instead of the worker). |
| 18 | `🤝️shared-worktree/👷️worker-status/🐧️linux/🟦️.ts` | partial | 30 / 63 | d9a463a0 12-21 00:17, a4148354 12-17 21:11 | 12-22 05:45 | **unclear** | Parallel versions of the worker status. The later save has the new life unit but not the deferred start added by d9a463a0f42 (12-21): `WorkerStatusInstallReadinessV1`, `pendingStart`, `--no-block` exist nowhere today. A trial three-way merge conflicts (4 conflicts; 9 more in `🍎️macos`, 4 in `📜️script.ts`); needs its author. |
| 19 | `⌨️cli/🧭️repo-cli/🧰️tools/✅️verify/🦀️.rs` | partial | 100 / 157 | 96fec9c8 12-07 12:53, 4061a9d1 12-06 03:39 | 12-22 09:22 | **intended** | Same removal of print custody and tool admission as row 16; large new code. |
| 20 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/REPAIR-SEMIO-FRAMEWORK-PIXELS-VP8L-HUFFMAN-TEST-BUILD/first-errors.md` | partial | 22 / 16 | f7277870 12-22 03:05 | 12-22 04:24 | **intended** | Generated build report of a newer check run (tree-20261222T0000). |
| 21 | `🤝️shared-worktree/🔁️replica/🧪️tests/🧓️stale-base.ts` | partial | 52 / 50 | 0aa75758 12-11 13:12, 31ba7e90 12-12 05:26 | 12-22 05:45 | **intended** | Test developed further; only two local names gone. |
| 22 | `🏃️process/🏗️build/🏠️machine-state/🟦️.ts` | partial | 18 / 5 | eb2e735f 12-18 07:06, 53df9fd9 12-15 21:11 | 12-22 08:01 | **intended** | Settling of an imageless mount point, with its texts: disk images are gone. |
| 23 | `🌉️mcp/🏠️workspace/🪪️headless-workspace-state/🦀️.rs` | partial | 23 / 5 | a4148354 12-17 21:11, 3093924c 12-04 23:20 | 12-22 03:25 | **intended** | History is served by `resource_history` in the new `🕰️artifact-history`; active work today (94 files). |
| 24 | `📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧪️tests/🧺️bun-cache/🟦️.ts` | partial | 30 / 9 | 4061a9d1 12-06 03:39, fa8a184f 11-27 11:17 | 12-22 12:33 | **intended** | Bun cache is a manual writer again, changed consistently in ten files of the folder today. It undoes a feature of 12-06: worth a glance by whoever did it. |
| 25 | `📚️library/🏗️build/🧰️tool-setup/📋️report/🧪️tests/🟦️.ts` | partial | 14 / 0 | 96fec9c8 12-07 12:53, 2dab52f8 12-09 22:49 | 12-22 08:01 | **intended** | Namespace selection test; its fixture was deleted and the report rewritten today. |
| 26 | `⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/query-route.json` | partial | 21 / 43 | 2dab52f8 12-09 22:49, a4148354 12-17 21:11 | 12-22 07:38 | **intended** | `localNative` renamed to `nativeRead`, many cases added. |
| 27 | `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/♻️pid-reuse/🟦️.ts` | partial | 29 / 18 | 3cde99d4 11-18 04:18, 4061a9d1 12-06 03:39 | 12-22 06:54 | **intended** | Heartbeat-based pid reuse replaced by recorded creation time. |
| 28 | `🌉️mcp/💡️inference/🪝️execution-and-job-seams/🦀️.rs` | partial | 34 / 3 | 7880cc36 10-17 21:15, 96fec9c8 12-07 12:53 | 12-22 03:21 | **intended** | `execution_not_wired_error` removed; no caller. |
| 29 | `📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs` | partial | 12 / 94 | a4148354 12-17 21:11, 95907161 12-17 04:24 | 12-22 03:43 | **intended** | Test developed (+94); signatures changed. |
| 30 | `📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` | partial | 11 / 18 | 1495e8af 12-19 03:52, b4927d2c 11-21 18:13 | 12-22 04:50 | **unclear** | Focus handling of 1495e8afd44: it calls `acknowledge_focus` and a `TreeWindowFocusRequested` command that are defined nowhere, in HEAD or in the tree. Owner of the wgpu shell: the definitions may never have been published. |
| 31 | `📚️library/🏗️build/🚪️door/🔣️.json` | partial | 9 / 1 | d9a463a0 12-21 00:17, a4148354 12-17 21:11 | 12-22 07:38 | **intended** | Part of the `nativeRead` change of row 1. |
| 32 | `📚️library/🏗️build/🚪️door/🧬️schema/🔣️.json` | partial | 12 / 1 | a4148354 12-17 21:11, 8b89a887 10-23 01:44 | 12-22 07:38 | **intended** | Part of the `nativeRead` change of row 1. |
| 33 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️15/REPAIR-SEMIO-FRAMEWORK-PIXELS-VP8L-HUFFMAN-TEST-BUILD/compile-health.json` | partial | 7 / 7 | f7277870 12-22 03:05 | 12-22 04:24 | **intended** | Generated build report of a newer check run. |
| 34 | `📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts` | partial | 9 / 15 | f7277870 12-22 03:05, 2dab52f8 12-09 22:49 | 12-22 05:45 | **intended** | Both HEAD and the tree have `verifyStaged`, written differently; the tree has the later, consistent form. |
| 35 | `📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts` | partial | 10 / 12 | f7277870 12-22 03:05, efff7f98 11-15 15:04 | 12-22 05:45 | **intended** | As row 34; `publishOnly` is now a flag. |
| 36 | `📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts` | partial | 26 / 90 | ee3a328d 12-02 19:25, a4148354 12-17 21:11 | 12-22 14:59 | **intended** | Rewritten (+90): shared line capture and room warnings. |
