# A child's pipe that never ends

Seen 22 Dec with Bun 1.4.2 on macOS: a child is aborted, traps the signal, exits 0; its stdout ends, its stderr never does, so `close` never fires (`runDiskWatermarkReclaimV1`, intermittent). `repro.mjs` is the smallest attempt at it, and it does **not** reproduce it (0 of 40 rounds with `for await`, 0 of 40 with `data` events, 0 of 40 on Node): the fault was seen only inside the test run, so it is not proven to be Bun's.

Rule: after `exit`, give the pipes a bounded time, then destroy them; never wait for `close` alone. Pattern: `🧹️disk-watermark/🔌️real`, cases in `🧪️tests/🛬️settle`.

## Other places that wait for `close`

Static heuristic (piped child, no `exit` handler or `destroy` within 30 lines), paths below `🧰️framework`. Not reviewed one by one, so this is a list of candidates, not of faults.

| File | Line | Timer nearby |
| --- | --- | --- |
| `🔨️modules/🏃️process/🏗️build/🎟️capacity/🛟️custodian/🟦️.ts` | 71 | no |
| `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/🟦️.ts` | 26 | no |
| `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🌱️growth-worker/🟦️.ts` | 111 | yes |
| `🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💿️disk-probe/🟦️.ts` | 82 | yes |
| `🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts` | 349 | yes |
| `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts` | 1460 | yes |
| `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` | 1446 | yes |
| `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | 136 | yes |
| `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` | 569 | yes |
| `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts` | 338 | yes |
| `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📤️publication/🎛️owner/🟦️.ts` | 82 | yes |
| `🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` | 559 | yes |
| `🔨️modules/⚙️runtime/🪶️portable/🚀️spawn/🟦️.ts` | 34 | yes |
| `🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` | 101 | yes |
| `🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts` | 760 | yes |
| `🛍️products/💻️os/🔨️modules/🌉️mcp/📦️binary/🟦️.ts` | 96 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts` | 88 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts` | 164 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts` | 597 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts` | 20 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts` | 243 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts` | 350 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🟦️.ts` | 154 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | 297 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | 505 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | 784 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | 805 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | 885 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟦️.ts` | 54 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟦️.ts` | 105 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs` | 519 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧮️operations/🟦️.ts` | 358 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🟦️.ts` | 124 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🟦️.ts` | 258 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️bootstrap/🧺️packs/🟦️.ts` | 114 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧲️adopt/🟦️.ts` | 104 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts` | 410 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts` | 446 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts` | 522 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️dry-import/🟦️.ts` | 19 | yes |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧱️consolidate/🟦️.ts` | 147 | no |
| `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/💽️storage/🟨️.mjs` | 283 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏗️buildscript/🟦️.ts` | 62 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🦀️native/🟦️.ts` | 49 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🎟️lease/🟦️.ts` | 26 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧯️stall/🟦️.ts` | 96 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🕸️graph/🔏️seal/📥️membership/🟦️.ts` | 22 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts` | 331 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts` | 522 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts` | 525 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts` | 539 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📜️script.ts` | 568 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts` | 297 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📥️admission/🟦️.ts` | 49 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🟦️.ts` | 44 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts` | 107 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts` | 117 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏃️contract-capture/🟦️.ts` | 46 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts` | 199 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/🚦️gate/🟦️.ts` | 143 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/⌨️command/🟦️.ts` | 68 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️selection/👁️watch/🛰️native/🟦️.ts` | 91 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/⌨️command/📜️script.ts` | 22 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/⌨️command/🟦️.ts` | 178 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🔓️open/🏃️runner/🟦️.ts` | 47 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🕸️fanout/🏃️runner/🟦️.ts` | 28 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🧭️planning/🏃️runner/🟦️.ts` | 84 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🛰️fleet/🏃️runner/🟦️.ts` | 111 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🛰️fleet/🏃️runner/🟦️.ts` | 185 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🛰️fleet/🏃️runner/🟦️.ts` | 220 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🛰️fleet/🏃️runner/🟦️.ts` | 268 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🏃️runner/🟦️.ts` | 105 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🏎️bench/🔁️preview/🏃️runner/🟦️.ts` | 76 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📏️incremental/🤝️concurrent/🏃️runner/🟦️.ts` | 174 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧱️job-limits/🟦️.ts` | 81 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧱️job-limits/🪟️job-object/🟦️.ts` | 29 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔭️read-oracle/🏃️run/🟦️.ts` | 63 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts` | 134 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts` | 27 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🏃️wrapper/🟦️.ts` | 43 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🟦️.ts` | 677 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🧹️containment/🟦️.ts` | 149 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🧒️maintenance/🟦️.ts` | 53 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/👷️agent/🔁️launcher.ts` | 14 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🟦️.ts` | 414 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts` | 73 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🟦️typescript/🧩️units/🟦️.ts` | 336 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪟️copy/directory.ts` | 27 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/🟦️.ts` | 78 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📜️manifest/🚪️worker/🟦️.ts` | 36 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🕸️mesh/🟦️.ts` | 96 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏞️task-view/🧱️hermetic/🟦️.ts` | 106 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔄️reload/🟨️.mjs` | 57 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/native.ts` | 103 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚀️launch/🟦️.ts` | 139 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-images/🟦️.ts` | 76 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts` | 163 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts` | 97 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs` | 23 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🧾️owner-records/🛡️bounded-read/🟨️.mjs` | 110 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🥾️supervisor/🟦️.ts` | 58 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts` | 249 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🟦️.ts` | 99 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🩹️repair/🟨️.mjs` | 61 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🚀️implementation/🟦️.ts` | 49 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧒️isolated/🟦️.ts` | 30 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts` | 254 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts` | 273 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🚀️launch/🟦️.ts` | 46 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs` | 86 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧶️nx/🧰️scratch/🟦️.ts` | 58 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/📜️script.ts` | 247 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/📜️script.ts` | 259 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/📜️script.ts` | 290 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/📜️script.ts` | 352 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🦀️cargo/🏃️action/🟦️.ts` | 28 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🚀️exec/🟦️.ts` | 75 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🚀️exec/🟦️.ts` | 110 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts` | 243 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⌨️command/🟦️.ts` | 80 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🔑️identity/🟦️.ts` | 13 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🟦️.ts` | 45 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📐️conformance/🏃️runner/🟦️.ts` | 132 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧱️prerequisites/🟦️.ts` | 66 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧵️pool/🚀️child/🟦️.ts` | 26 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧰️needs/🟦️.ts` | 137 | no |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🏃️command/🟦️.ts` | 50 | yes |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🏃️command/🟦️.ts` | 50 | yes |
| `🛍️products/🦑️repo/🔨️modules/🚀️launcher/📌️runtime-pin/⌨️command/🟦️.ts` | 104 | no |

## Shared helper (22 Dec)

`🧰️framework/🔨️modules/🏃️process/🛬️settle/🟦️.ts` `onChildEndV1(child, listener)`: once on `close`, or 5 s after `exit` with the pipes destroyed (test `🧪️tests/🟦️.test.ts`, 2/2). Used now by the six sites of the table marked without a timer: capacity custodian (tests 1/1), checkout-snapshot stamps, os mcp binary, unit-cache buildscript, unit-cache gc native (tests 8/8), unit-cache stall (these four: parsed, no test run). The other sites of the table are still open.

Decision of the coordinator (22 Dec): the remaining `close`-only sites of the table above go to nobody for now; the table is the list.
