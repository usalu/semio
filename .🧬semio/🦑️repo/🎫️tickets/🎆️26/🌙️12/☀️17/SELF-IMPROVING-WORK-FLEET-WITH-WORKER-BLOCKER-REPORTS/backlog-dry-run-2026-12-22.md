# Backlog dry run before install A's promotion (2026-12-22 13:55)

These are the never-published backlogs of g1-m02, g1-m07, g1-m08, g1-m13 and g1-m14, classified by install A's publish rules against live and the fleet journal. The saves come from a sha-checked gate read in `~/.local/share/semio/unpublished-edits-2026-12-22/<origin>/`. Two passes were made: one for files edited after the last fleet put, and a conflict pass for files of unknown size.

**Base:** the fleet journal version of the path at the worker's edit time. A worker that lagged may have had an older base.

## Outcome per machine

| Machine | On top | New | Clean merge | Clash (held) | No base (held) | Deleted on live (held) | Junk |
|---|---|---|---|---|---|---|---|
| g1-m02 | 17 | 21 | 0 | 0 | 0 | 0 | 18 |
| g1-m07 | 5 | 9 | 0 | 0 | 0 | 0 | 7 |
| g1-m08 | 1465 | 825 | 39 | 31 | 3 | 1 | 61 |
| g1-m13 | 200 | 61 | 0 | 4 | 0 | 0 | 9 |
| g1-m14 | 375 | 36 | 0 | 0 | 0 | 0 | 131 |

## (a) Files where live has moved on since the machine's base

| Machine | Outcome | Judgement | Edit | Live head (time, origin) | Base | Path |
|---|---|---|---|---|---|---|
| g1-m08 | clean-merge | clean | 12-22 02:48 | 12-22 04:50 g1-server | a7c91bdd18f5 | `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:48 | 12-22 04:50 g1-server | 3b57575441c7 | `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:48 | 12-22 04:50 g1-server | 309cd6a92fdb | `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:48 | 12-22 04:50 g1-server | 3b2dfd42a761 | `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:48 | 12-22 04:50 g1-server | 35a9d4570b18 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:48 | 12-22 04:50 g1-server | 35ccb6005b54 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | bba4b75250af | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | dee0121e94e3 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | 7d2f4dbdb5db | `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | a5c378d804d3 | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | db1ff0ca2622 | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-21 13:56 | 12-22 03:48 g1-server | 91a24dfa619d | `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-21 13:56 | 12-22 03:48 g1-server | fa80142e7b7c | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-21 08:56 | 12-22 03:48 g1-server | 8f6b3a68e5f9 | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | fa38757aa402 | `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-21 13:56 | 12-22 03:48 g1-server | 2da4b95b0c8a | `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | 339a9c3e1d64 | `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | ca0e2e81b200 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | 64ce0558baa1 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:48 g1-server | e781507a0494 | `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:53 | 12-22 04:56 g1-server | a31dfa3b7916 | `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-21 21:32 | 12-22 06:02 g1-m02 | 9674d4349aea | `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:59 g1-server | 8d1cca4f08b5 | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:59 g1-server | 49caedeb0321 | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:59 g1-server | da819373ae20 | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 23:19 | 12-22 03:59 g1-server | 313bbd975ac9 | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:52 | 12-22 03:59 g1-server | 2be84e44f1f1 | `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:52 | 12-22 03:59 g1-server | 3629bc55c945 | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:52 | 12-22 04:05 g1-server | 89e9d0b0e5c6 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:52 | 12-22 04:05 g1-server | a2bc3896cb1b | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:52 | 12-22 04:05 g1-server | c730286cbe89 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-22 02:52 | 12-22 04:11 g1-server | 1e5af638f338 | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock` |
| g1-m08 | clean-merge | clean | 12-20 18:31 | 12-21 03:40 g1-m01 | 29ee26c4028f | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📂️roster/🦀️.rs` |
| g1-m08 | clean-merge | clean | 12-21 21:48 | 12-22 03:29 g1-m22 | b8ad86113e14 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-22 02:22 | 12-22 03:06 g1-m22 | 469a6cf95da1 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-20 22:44 | 12-22 02:43 g1-m01 | 00f7bf70ed83 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧪️tests/physical-charges.test.ts` |
| g1-m08 | clean-merge | clean | 12-22 06:01 | 12-22 06:10 g1-server | fb8de218fee6 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-20 16:45 | 12-21 14:20 g1-m15 | 5ffbcef445c7 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🟦️.ts` |
| g1-m08 | held-no-base | - | 12-20 16:46 | 12-21 14:28 g1-m15 | - | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/ownership.json` |
| g1-m08 | held-no-base | - | 12-20 16:43 | 12-21 14:28 g1-m15 | - | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/windows-ownership.json` |
| g1-m08 | held-conflict | two real changes | 12-20 16:44 | 12-22 07:33 g1-server | 441f02988228 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧬️schema/🔣️.json` |
| g1-m08 | held-conflict | two real changes | 12-22 01:21 | 12-22 06:00 g1-m03 | 38700b8c1648 | `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/🟦️.ts` |
| g1-m08 | held-no-base | - | 12-21 04:37 | 12-21 05:04 g1-m02 | - | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🔒️provenance-gate/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-21 05:47 | 12-21 14:53 g1-m01 | 1fca271b744b | `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-20 20:56 | 12-22 06:38 g1-m17 | 196d3fc7ce9e | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-20 23:51 | 12-21 15:48 g1-m21 | cb18b3a22db4 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` |
| g1-m08 | clean-merge | clean | 12-22 01:21 | 12-22 06:38 g1-server | 1be2970405bc | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-22 03:50 | 12-22 04:18 g1-m22 | 9187c647ef34 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-20 17:11 | 12-21 09:15 g1-m07 | b84747274de9 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests/cache.json` |
| g1-m08 | held-conflict | two real changes | 12-20 17:31 | 12-20 18:13 g1-server | a76b4829115c | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/📜️script.ts` |
| g1-m08 | held-conflict | two real changes | 12-20 17:12 | 12-22 05:45 g1-server | 14e2e6947451 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-21 09:17 | 12-22 05:45 g1-server | d2ca62f4ab90 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-20 17:44 | 12-21 20:26 g1-server | b261b640d2bc | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/📦️packages/🦀️rust/Cargo.toml` |
| g1-m08 | clean-merge | clean | 12-22 01:06 | 12-22 04:41 g1-m01 | 4eddccc50cb7 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs` |
| g1-m08 | clean-merge | clean | 12-20 17:50 | 12-21 14:50 g1-server | 74309430192a | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/📜️diagnostics/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-20 22:45 | 12-22 02:44 g1-m01 | 1f0f5761901e | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🧪️tests/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-20 17:11 | 12-21 17:36 g1-m10 | 6b9b4b690514 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` |
| g1-m08 | held-conflict | two real changes | 12-21 22:37 | 12-22 03:25 g1-m01 | 0d87bf02f913 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-21 22:37 | 12-22 03:25 g1-m01 | bcf6ec0d223e | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🗂️workspace/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-21 22:37 | 12-22 03:25 g1-m01 | 4128e51ee05a | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-20 17:52 | 12-21 09:12 g1-m22 | 92bf3d0c268e | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/⌨️command/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-21 06:47 | 12-21 09:21 g1-m07 | 4e2ad249899f | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🔁️root-rebase/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-20 18:01 | 12-20 19:43 g1-server | 815b7ed0afd6 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧊️volume/🟦️.ts` |
| g1-m08 | held-deleted-on-live | - | 12-20 18:02 | 12-20 20:15 g1-server | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧊️volume/🧪️tests/⌨️command/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-20 18:02 | 12-20 20:15 g1-server | 6f2c6b7f3d6f | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧊️volume/🧪️tests/🫥️idle/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-21 23:03 | 12-22 05:45 g1-server | 37956f114664 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-20 18:23 | 12-21 21:40 g1-m20 | 9850eab04b2f | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-22 05:04 | 12-22 05:45 g1-server | ebffd6b867f7 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧪️tests/🐍️.py` |
| g1-m08 | held-conflict | two real changes | 12-22 05:04 | 12-22 05:45 g1-server | c574dce407be | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧪️tests/🟦️.ts` |
| g1-m08 | clean-merge | clean | 12-22 05:04 | 12-22 05:45 g1-server | 6f69d2bcad79 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧪️tests/🧫️fixtures/🔣️.json` |
| g1-m08 | held-conflict | two real changes | 12-22 05:04 | 12-22 05:45 g1-server | 7b86b17d9e40 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-22 03:43 | 12-22 05:45 g1-server | 76a9873e310c | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/🦀️.rs` |
| g1-m08 | held-conflict | two real changes | 12-22 05:04 | 12-22 05:45 g1-server | 1ea2eadd1365 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts` |
| g1-m08 | held-conflict | two real changes | 12-22 05:23 | 12-22 05:45 g1-server | 1263f0cdc223 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧪️tests/🧬️replay-history.ts` |
| g1-m13 | held-conflict | two real changes | 12-22 01:54 | 12-22 02:18 g1-m07 | 8a60fa18e743 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts` |
| g1-m13 | held-conflict | two real changes | 12-21 20:12 | 12-22 02:18 g1-m07 | e8841bcf5af9 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🧪️tests/ensure.test.ts` |
| g1-m13 | held-conflict | two real changes | 12-21 20:07 | 12-22 01:33 g1-m07 | 910e847c6716 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts` |
| g1-m13 | held-conflict | two real changes | 12-21 20:08 | 12-21 22:10 g1-m20 | bc00e0d5d23e | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/♻️recovery/🟦️.ts` |

## Paths in more than one backlog

| Path | Machines | Outcomes |
|---|---|---|
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` | g1-m02, g1-m08, g1-m14 | on-top, clean-merge, on-top |
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` | g1-m02, g1-m08, g1-m14 | on-top, clean-merge, on-top |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock` | g1-m02, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock` | g1-m02, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock` | g1-m02, g1-m08 | on-top, on-top |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock` | g1-m02, g1-m08 | on-top, on-top |
| `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` | g1-m02, g1-m08, g1-m14 | on-top, clean-merge, on-top |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock` | g1-m02, g1-m14 | on-top, on-top |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs` | g1-m07, g1-m08 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.json` | g1-m07, g1-m08 | on-top, on-top |
| `✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/conformance.test.ts` | g1-m08, g1-m13 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🪟️manifest-and-media/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` | g1-m08, g1-m13 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs` | g1-m08, g1-m13 | on-top, on-top |
| `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock` | g1-m08, g1-m14 | clean-merge, on-top |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` | g1-m08, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs` | g1-m08, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs` | g1-m08, g1-m13 | held-conflict, on-top |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts` | g1-m08, g1-m13 | on-top, on-top |
| `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock` | g1-m13, g1-m14 | on-top, on-top |
| `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/📥️admission/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️app-typed-command-full-operation/🚫️cancellation-publication-boundaries/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract/🪟️mounted-owned-child/📦️driver/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/🟦️.ts` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` | g1-m13, g1-m14 | on-top, on-top |

## (d) Junk that should not go out

| Machine | Kind | Path |
|---|---|---|
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` |
| g1-m02 | temp/log/generated | `🌎️hub/.858d2ab` |
| g1-m02 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock` |
| g1-m02 | temp/log/generated | `🌎️hub/.cc3c6b2` |
| g1-m02 | temp/log/generated | `🌎️hub/.f2c7041` |
| g1-m02 | temp/log/generated | `🎓️teaching/🏛️architecture/.DS_Store` |
| g1-m02 | temp/log/generated | `🎓️teaching/🏛️architecture/📚️course/.DS_Store` |
| g1-m02 | temp/log/generated | `🎓️teaching/🏛️architecture/📚️course/📦️packages/.DS_Store` |
| g1-m02 | temp/log/generated | `🎓️teaching/🏛️architecture/📚️course/📦️packages/🟦️typescript/.DS_Store` |
| g1-m07 | temp/log/generated | `.🧬semio/🦑️repo/.DS_Store` |
| g1-m07 | temp/log/generated | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/.DS_Store` |
| g1-m07 | temp/log/generated | `.🧬semio/🦑️repo/🚧️blockers/xtest.jsonl.lock` |
| g1-m07 | temp/log/generated | `✏️s/.f891208` |
| g1-m07 | temp/log/generated | `🌎️hub/.fb27c23` |
| g1-m07 | temp/log/generated | `🎓️teaching/.2998ff6` |
| g1-m07 | temp/log/generated | `🏢️semio-tech/.20b921b` |
| g1-m08 | temp/log/generated | `✏️s/.178c472` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock` |
| g1-m08 | temp/log/generated | `🎓️teaching/.48df775` |
| g1-m08 | temp/log/generated | `🏢️semio-tech/.9ae5703` |
| g1-m08 | temp/log/generated | `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🏗️fem/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🎮️control/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/📣️effect/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧠️logic/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📜️imperative/🧩️extensions/🧮️math/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock` |
| g1-m08 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` |
| g1-m13 | temp/log/generated | `✏️s/.25907c4` |
| g1-m13 | temp/log/generated | `✏️s/.5155327` |
| g1-m13 | temp/log/generated | `✏️s/.f9e1025` |
| g1-m13 | temp/log/generated | `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock` |
| g1-m13 | temp/log/generated | `🌎️hub/.8b9b679` |
| g1-m13 | temp/log/generated | `🌎️hub/.9495c7d` |
| g1-m13 | temp/log/generated | `🎓️teaching/.7983602` |
| g1-m13 | temp/log/generated | `🎓️teaching/.a6218b1` |
| g1-m13 | temp/log/generated | `🏢️semio-tech/.0323905` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock` |
| g1-m14 | temp/log/generated | `🧰️framework/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/➗️mathematical/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌀️procedural/🫀️foundation/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🎞️animate/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏭️process/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/💠️lowpoly/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/💡️reasoning/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📐️cad/🧩️extensions/📐️spatial-shape/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📐️cad/🧩️extensions/🔥️aec-building-energy/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📖️playbook/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📜️imperative/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🔋️energy/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🔋️energy/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🔱️trinity/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🕸️dag/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/⚡️idf/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🧩️puzzle/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🧱️block/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🧱️slabs/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪟️windows/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪵️beams/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🧑‍💻dev/🌊️flow/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🧑‍💻dev/💡️services/Cargo.lock` |
| g1-m14 | temp/log/generated | `✏️s/🧑‍💻dev/📐️cad/Cargo.lock` |
| g1-m14 | temp/log/generated | `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock` |
| g1-m14 | temp/log/generated | `🧰️framework/🛍️products/🦑️repo.tmp` |
| g1-m14 | temp/log/generated | `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge/Cargo.lock` |
| g1-m14 | temp/log/generated | `🧰️framework/🛍️products/🦑️repo/🔨️modules.tmp` |
| g1-m14 | temp/log/generated | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.tmp` |

## (b) Applying the backlog to a clone of live (14:10)

- **Applied:** 1911 rows (1882 paths) of on-top, new and clean-merge outcomes under `🧰️framework/` and `✏️s/`, in edit order, with junk and held rows skipped. The clone is a clonefile copy of live from 13:25 (200,780 files).
- **First import check:** 49 unresolved imports or Rust `mod` targets that live does not have (m08 37, m14 8, m13 4). Examples:
  - the en1998 and en1997 mutation folders;
  - norm inference modules;
  - the process3d editor;
  - 💻️os 🌉️mcp, 📺️renderer and 🔌️plugin;
  - `⌨️cli/🧭️repo-cli` → run-record;
  - 🎚️mode/🧭️selection.
- **Cause:** every one of them is a file in a **new folder on the worker**. Nobody has ever published into these folders, so the save's folder set did not include them.
- **Fetched:** all 84 files from the workers (m08 62, m14 13, m13 9). They are saved sha-checked into the backlog and its index (`newFolder: true`). No import target was missing on the worker itself.
- **After fetching:**
  - 0 unresolved imports that live does not have, and 2 that live has are fixed;
  - the native's TS closure, 9 kernels with 4584 files, has 0 unresolved in both the clone and live.
- **Not checked:** duplicate declarations, and type or compile errors. Those need cargo and tsc (point c).
- **Consequence:** the saves undercount wherever a worker created new folders. The backlog-only folder set finds them only once something imports them.
