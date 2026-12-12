# Fleet convergence of g1-m02: classification, undo assessment, cause, plan

Read-only evidence run. Nothing was written to the store or to tracked files. Scripts: `fleet-convergence-classify.ts`, `fleet-convergence-queue2.ts`, `fleet-convergence-merge-preview.py`, `fleet-convergence-history.ts`, `fleet-convergence-report.py`. Lists for the plan: `fleet-convergence-restore-91.list`, `fleet-convergence-merge-34.list`, `fleet-convergence-manual-2.list`, `fleet-convergence-overwrites.list`, `fleet-convergence-overwrites-not-in-backups.list`, `fleet-convergence-after-backup.list`.

## 1. Classification of the 439 files (store fold = newest snapshot + journal to the heads)

The local register is nearly empty (2,232 puts, 99,311 links, 85,530 deletes), so almost no file has a recorded base. The "base" used here is the store winner at the snapshot cursor plus the Git HEAD blob as a proxy.

| class | meaning | count |
|---|---|---|
| (a) | store unchanged or path unknown to store, safe to publish | 237 (237 new local only) |
| (b) | store changed by others since local base, conflict | 0 with a real register base; 34 under the HEAD proxy (below) |
| (c) | path new on both sides (no base, store has a version) | 202 (75 byte-identical, 127 differ) |
| (d) | deleted in the store | 0 |

The 439-file list is exactly the 439 non-directory entries of `files-since-0300.tar` (verified; the tar has 878 members because of `._` AppleDouble twins). The list contains 194 paths ignored by `.gitignore` (184 under the repo cache), 193 of them class (a). `files.txt` (370) is a subset-overlap; the 119 extra paths of `files.txt` classify as 118 (a) plus 1 local-missing (`.claude/scheduled_tasks.lock`).

### (b) real-base conflicts: none

### (d) store deletions: none

### (b) under the HEAD proxy: 34 files where HEAD differs from the store and from local (3-way merge via `git merge-file local HEAD store`)

| path | store origin | hlc (UTC-local) | store bytes | local bytes | queued | merge vs HEAD |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts` | g1-m03 | 12-11 02:53 | 112751 | 110700 | False | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/🧪️tests/🧵️retained/🦀️.rs` | g1-server | 12-11 02:55 | 12164 | 11345 | True | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📦️inventory/🧪️tests/🟦️.ts` | g1-server | 12-11 02:50 | 4196 | 4197 | True | conflicts:1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.json` | g1-m11 | 12-11 03:10 | 75226 | 75467 | True | clean |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree.json` | g1-m11 | 12-11 03:10 | 7985 | 7958 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🔣️.json` | g1-server | 12-11 03:01 | 4919 | 4550 | False | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json` | g1-server | 12-11 02:40 | 36918 | 32072 | False | conflicts:5 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts` | g1-server | 12-11 03:01 | 36368 | 33673 | False | conflicts:1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | g1-server | 12-11 02:52 | 53605 | 50282 | False | conflicts:2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts` | g1-server | 12-11 02:40 | 58106 | 57128 | False | conflicts:1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧱️consolidate/🟦️.ts` | g1-server | 12-11 02:54 | 17950 | 18148 | False | conflicts:1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts` | g1-server | 12-11 03:01 | 278928 | 272119 | False | conflicts:8 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🌱️incremental/🟦️.ts` | g1-m11 | 12-11 03:10 | 13179 | 13757 | False | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts` | g1-server | 12-11 02:43 | 21530 | 21420 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts` | g1-m03 | 12-11 02:56 | 49533 | 49700 | False | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️texts/🔣️.json` | g1-server | 12-11 02:40 | 198131 | 198345 | False | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts` | g1-server | 12-11 02:43 | 46240 | 42540 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts` | g1-server | 12-11 02:43 | 12576 | 12677 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts` | g1-server | 12-11 02:50 | 4658 | 6345 | True | conflicts:1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts` | g1-m14 | 12-11 02:45 | 14562 | 14586 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts` | g1-server | 12-11 02:40 | 86748 | 80481 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json` | g1-m14 | 12-11 02:45 | 124345 | 124038 | False | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` | g1-server | 12-11 02:58 | 67336 | 68002 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🧪️tests/🟦️.ts` | g1-server | 12-11 02:43 | 13019 | 7909 | False | conflicts:3 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` | g1-m14 | 12-11 02:45 | 70309 | 70662 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` | g1-server | 12-11 02:43 | 23913 | 23619 | True | conflicts:1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts` | g1-m14 | 12-11 03:05 | 83848 | 87055 | True | conflicts:1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts` | g1-server | 12-11 02:43 | 3547 | 4227 | True | conflicts:1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json` | g1-server | 12-11 02:41 | 7490 | 7396 | True | clean |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` | g1-server | 12-11 02:43 | 7645 | 6276 | True | conflicts:2 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | g1-server | 12-11 03:01 | 246614 | 245914 | True | clean |
| `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🏗️assembly/🦀️.rs` | g1-server | 12-11 03:04 | 55878 | 55933 | True | conflicts:1 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🦀️.rs` | g1-server | 12-11 03:01 | 56489 | 56468 | True | conflicts:1 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/end-to-end-verification-2026-12-09.md` | g1-server | 12-11 02:45 | 36648 | 36662 | False | conflicts:1 |

### (c) both sides have the path, no base: summary

Preview breakdown (tracked, HEAD==store, HEAD==local, merge verdict): (True, True, False, 'clean'): 91; (True, False, False, 'clean'): 17; (True, False, True, 'clean'): 1; (True, False, False, 'conflicts:1'): 11; (True, False, False, 'conflicts:5'): 1; (True, False, False, 'conflicts:2'): 2; (False, None, None, None): 2; (True, False, False, 'conflicts:8'): 1; (True, False, False, 'conflicts:3'): 1

91 differing files have HEAD equal to the store version: the local edit is a pure edit on top of the store content, so the local file can be published as a clean successor after the store content is applied and the local diff re-applied (`fleet-convergence-restore-91.list`). 2 files are untracked and need a manual look (`fleet-convergence-manual-2.list`).

#### (c) full list

| path | sub | store origin | hlc | store bytes | local bytes | local mtime | diffstat |
|---|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🔒️sealed/🧬️schema/🔣️.json` | identical | g1-server | 12-11 03:01 | 1518 | 1518 | 12-10 09:20 |  |
| `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🔒️sealed/🟦️.ts` | identical | g1-server | 12-11 03:01 | 2780 | 2780 | 12-10 09:20 |  |
| `🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🟦️.ts` | identical | g1-server | 12-11 03:01 | 7124 | 7124 | 12-10 10:13 |  |
| `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🔐️consent-stall/🟦️.ts` | identical | g1-m03 | 12-11 02:49 | 10696 | 10696 | 12-10 10:13 |  |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:49 | 15107 | 16291 | 12-10 17:11 | 18/1 |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts` | differs | g1-server | 12-11 02:49 | 15060 | 15652 | 12-10 17:08 | 11/4 |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts` | differs | g1-m03 | 12-11 02:53 | 112751 | 110700 | 12-10 10:13 | 7/12 |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts` | differs | g1-server | 12-11 02:49 | 21183 | 21514 | 12-10 12:53 | 3/0 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:59 | 20311 | 21520 | 12-10 22:53 | 16/3 |
| `🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts` | differs | g1-server | 12-11 02:59 | 19752 | 20093 | 12-10 22:14 | 5/2 |
| `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🟦️.ts` | differs | g1-server | 12-11 02:49 | 640 | 696 | 12-10 21:30 | 1/1 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🐚️shell/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:49 | 3675 | 4363 | 12-10 16:32 | 6/0 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🐚️shell/🟦️.ts` | differs | g1-server | 12-11 03:12 | 3559 | 4361 | 12-10 16:32 | 5/3 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📈️grow/🟦️.ts` | differs | g1-server | 12-11 02:49 | 6214 | 7587 | 12-10 21:29 | 17/0 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪜️growth/🟦️.ts` | identical | g1-server | 12-11 02:49 | 15999 | 15999 | 12-10 10:13 |  |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:49 | 21094 | 21094 | 12-10 10:13 |  |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🚰️drain/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:49 | 2143 | 2143 | 12-10 09:20 |  |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🚰️drain/🟦️.ts` | identical | g1-m03 | 12-11 02:53 | 2946 | 2946 | 12-10 09:20 |  |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts` | identical | g1-server | 12-11 02:42 | 146378 | 146378 | 12-10 09:20 |  |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧬️schema/admission.json` | identical | g1-server | 12-11 02:49 | 1027 | 1027 | 12-10 09:20 |  |
| `🧰️framework/🔨️modules/🏃️process/🛑️interruption/🟦️.ts` | identical | g1-server | 12-11 02:58 | 1788 | 1788 | 12-10 23:13 |  |
| `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🕸️wasm/📦️delivery/🟦️.ts` | identical | g1-server | 12-11 02:40 | 2402 | 2402 | 12-11 01:17 |  |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/⏱️eval-session/🔒️window-tick-latch/🦀️.rs` | differs | g1-server | 12-11 02:40 | 15250 | 15642 | 12-10 21:47 | 7/5 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/🧪️tests/🧵️retained/🦀️.rs` | differs | g1-server | 12-11 02:55 | 12164 | 11345 | 12-10 03:10 | 14/15 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs` | differs | g1-server | 12-11 02:40 | 39768 | 40279 | 12-11 01:58 | 1/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🔣️.json` | differs | g1-server | 12-11 02:40 | 340 | 400 | 12-10 22:45 | 2/1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/📖️texts/🔣️.json` | differs | g1-server | 12-11 02:50 | 2057 | 2273 | 12-10 22:45 | 4/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:50 | 1063 | 1123 | 12-10 22:45 | 3/2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📦️inventory/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:50 | 4196 | 4197 | 12-10 03:20 | 1/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:50 | 1780 | 1796 | 12-10 22:45 | 1/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts` | differs | g1-server | 12-11 02:50 | 5965 | 6259 | 12-10 22:45 | 4/4 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/🔣️.json` | differs | g1-server | 12-11 02:50 | 8285 | 8890 | 12-10 22:46 | 31/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:50 | 74872 | 78519 | 12-10 23:11 | 41/15 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:50 | 637 | 682 | 12-10 22:45 | 3/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🟦️.ts` | differs | g1-server | 12-11 02:43 | 3871 | 3991 | 12-10 22:45 | 3/3 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts` | differs | g1-server | 12-11 02:40 | 25357 | 25434 | 12-11 01:17 | 3/3 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:40 | 1534 | 1629 | 12-10 22:45 | 6/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts` | differs | g1-server | 12-11 02:40 | 2134 | 2695 | 12-10 22:45 | 5/3 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧩️contribution/🟦️.ts` | differs | g1-server | 12-11 02:40 | 5539 | 5614 | 12-10 23:12 | 1/1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🏭️producers/🟦️.ts` | differs | g1-server | 12-11 02:49 | 1687 | 1911 | 12-10 22:46 | 3/3 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:49 | 2794 | 2809 | 12-10 23:11 | 1/1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts` | differs | g1-server | 12-11 02:40 | 21257 | 21346 | 12-10 22:46 | 2/2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🔨️modules/🏃️process.json` | identical | g1-server | 12-11 02:49 | 29293 | 29293 | 12-10 12:59 |  |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library.json` | differs | g1-m11 | 12-11 03:10 | 75226 | 75467 | 12-10 12:59 | 1/0 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree.json` | differs | g1-m11 | 12-11 03:10 | 7985 | 7958 | 12-10 12:59 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🔣️.json` | differs | g1-server | 12-11 03:01 | 4919 | 4550 | 12-10 10:13 | 4/5 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:40 | 36918 | 32072 | 12-10 10:13 | 2/51 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🟦️.ts` | differs | g1-server | 12-11 03:01 | 36368 | 33673 | 12-10 10:13 | 3/30 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:40 | 24110 | 24110 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts` | identical | g1-server | 12-11 03:01 | 90892 | 90892 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/📖️texts/🔣️.json` | identical | g1-server | 12-11 02:50 | 8888 | 8888 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🗑️ledger/🟦️.ts` | identical | g1-server | 12-11 02:50 | 11213 | 11213 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🔗️replica/🟦️.ts` | identical | g1-server | 12-11 02:50 | 15198 | 15198 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | differs | g1-server | 12-11 02:52 | 53605 | 50282 | 12-10 10:13 | 10/47 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts` | identical | g1-server | 12-11 02:40 | 39482 | 39482 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 8645 | 8645 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚧️quarantine/📖️texts/🔣️.json` | identical | g1-server | 12-11 02:50 | 1426 | 1426 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚧️quarantine/🟦️.ts` | differs | g1-server | 12-11 02:40 | 6314 | 6261 | 12-10 09:20 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 15834 | 15834 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts` | identical | g1-server | 12-11 02:50 | 11283 | 11283 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🟦️.ts` | identical | g1-server | 12-11 02:40 | 27858 | 27858 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛟️supervisor/🟦️.ts` | differs | g1-server | 12-11 02:40 | 58106 | 57128 | 12-10 10:13 | 0/11 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧵️module-hold/📖️texts/🔣️.json` | differs | g1-server | 12-11 02:50 | 4179 | 1066 | 12-10 12:51 | 9/44 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧵️module-hold/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 4392 | 4392 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧵️module-hold/🔗️replica/🟦️.ts` | identical | g1-server | 12-11 02:50 | 10538 | 10538 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧵️module-hold/🟦️.ts` | identical | g1-server | 12-11 02:40 | 25694 | 25694 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🐕️apply-stall/🟦️.ts` | identical | g1-server | 12-11 02:40 | 9716 | 9716 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧱️consolidate/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 3272 | 3272 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧱️consolidate/🟦️.ts` | differs | g1-server | 12-11 02:54 | 17950 | 18148 | 12-10 10:13 | 15/6 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts` | differs | g1-server | 12-11 03:01 | 278928 | 272119 | 12-10 10:13 | 17/93 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` | identical | g1-server | 12-11 02:50 | 14100 | 14100 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📖️texts/🔣️.json` | identical | g1-server | 12-11 02:40 | 158175 | 158175 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts` | differs | g1-m11 | 12-11 03:10 | 38111 | 39617 | 12-10 10:13 | 13/5 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:43 | 78431 | 78431 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪦️lane-units/🟦️.ts` | differs | g1-server | 12-11 02:43 | 8711 | 8725 | 12-10 17:19 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🟦️.ts` | differs | g1-server | 12-11 02:43 | 2149 | 6192 | 12-10 17:19 | 67/6 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🟦️reservation.ts` | identical | g1-server | 12-11 02:43 | 5283 | 5283 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🌱️incremental/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 5885 | 5885 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🌱️incremental/🟦️.ts` | differs | g1-m11 | 12-11 03:10 | 13179 | 13757 | 12-10 17:19 | 5/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts` | identical | g1-server | 12-11 02:43 | 114460 | 114460 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts` | differs | g1-server | 12-11 02:43 | 21530 | 21420 | 12-10 16:28 | 10/6 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📐️layout/🟦️.ts` | differs | g1-server | 12-11 02:50 | 13007 | 13244 | 12-10 21:34 | 2/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🔣️.json` | differs | g1-server | 12-11 02:50 | 969 | 1092 | 12-10 22:55 | 8/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🟦️.ts` | differs | g1-server | 12-11 02:50 | 11328 | 12039 | 12-10 23:14 | 4/4 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🧬️schema.json` | differs | g1-server | 12-11 02:50 | 622 | 677 | 12-10 22:55 | 4/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🎯️lane/🧪️tests/🟦️.test.ts` | differs | g1-server | 12-11 02:50 | 8547 | 8558 | 12-10 17:22 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧭️volume/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:50 | 1434 | 1482 | 12-10 17:22 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts` | differs | g1-server | 12-11 02:50 | 44087 | 45840 | 12-10 17:08 | 14/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts` | differs | g1-m03 | 12-11 02:56 | 49533 | 49700 | 12-10 21:30 | 9/7 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛠️native-toolchain/🟦️.ts` | differs | g1-server | 12-11 02:43 | 4114 | 4278 | 12-10 16:09 | 3/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/⏱️deadline/🧪️tests/🚀️release.test.ts` | differs | g1-server | 12-11 03:04 | 2908 | 2914 | 12-10 17:22 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🔬️charge-order.test.ts` | differs | g1-server | 12-11 02:43 | 3235 | 3293 | 12-10 17:22 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts` | differs | g1-server | 12-11 02:43 | 27647 | 27738 | 12-10 16:07 | 3/3 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:43 | 9546 | 9546 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts` | identical | g1-server | 12-11 02:43 | 12355 | 12355 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json` | differs | g1-m11 | 12-11 03:10 | 42256 | 42309 | 12-10 10:13 | 1/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts` | identical | g1-server | 12-11 02:43 | 22939 | 22939 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️texts/🔣️.json` | differs | g1-server | 12-11 02:40 | 198131 | 198345 | 12-10 14:45 | 4/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🕸️graph/📥️adoption/🟦️.ts` | identical | g1-server | 12-11 03:12 | 21346 | 21346 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 69228 | 69228 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` | identical | g1-server | 12-11 02:43 | 254950 | 254950 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:43 | 4253 | 4270 | 12-10 17:22 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-registry/⌨️command/🟦️.ts` | differs | g1-server | 12-11 02:43 | 9565 | 9910 | 12-10 16:14 | 1/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts` | differs | g1-server | 12-11 02:43 | 46240 | 42540 | 12-10 14:39 | 17/57 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎚️convergence/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:43 | 1460 | 1460 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎚️convergence/🟦️.ts` | identical | g1-server | 12-11 02:43 | 1889 | 1889 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🚪️door/🟦️.ts` | differs | g1-server | 12-11 02:43 | 12576 | 12677 | 12-10 14:39 | 4/3 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:50 | 4658 | 6345 | 12-10 14:42 | 38/20 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts` | differs | g1-m14 | 12-11 02:45 | 14562 | 14586 | 12-10 14:39 | 18/19 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts` | differs | g1-server | 12-11 02:40 | 86748 | 80481 | 12-10 14:39 | 14/75 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:43 | 183431 | 183431 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🟦️.ts` | identical | g1-server | 12-11 02:40 | 95426 | 95426 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🌐️host/🟦️.ts` | differs | g1-server | 12-11 02:43 | 12969 | 13016 | 12-10 03:29 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 1290 | 1290 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs` | identical | g1-server | 12-11 02:43 | 4899 | 4899 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:50 | 5847 | 5847 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs` | identical | g1-server | 12-11 02:43 | 13709 | 13709 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🌐️host/🟦️.ts` | differs | g1-server | 12-11 02:43 | 57942 | 57983 | 12-10 16:08 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/♻️recycle/🟦️.ts` | differs | g1-server | 12-11 02:43 | 5710 | 6988 | 12-10 14:45 | 18/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧬️schema/🔣️.json` | differs | g1-m14 | 12-11 02:45 | 124345 | 124038 | 12-10 10:13 | 0/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏛️service/🧯️failure/🟨️.d.mts` | differs | g1-server | 12-10 16:20 | 7244 | 7476 | 12-10 03:29 | 2/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏛️service/🧯️failure/🟨️.mjs` | differs | g1-server | 12-11 02:43 | 29626 | 30432 | 12-10 12:53 | 9/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` | differs | g1-server | 12-11 02:58 | 67336 | 68002 | 12-10 14:46 | 10/6 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:43 | 3253 | 3895 | 12-10 16:01 | 4/5 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🟦️.ts` | differs | g1-server | 12-11 02:43 | 3614 | 3735 | 12-10 16:01 | 2/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:43 | 13019 | 7909 | 12-10 17:24 | 8/70 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:43 | 8026 | 8026 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts` | identical | g1-server | 12-11 02:43 | 13667 | 13667 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛌️idle/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:43 | 12450 | 12458 | 12-10 17:22 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` | differs | g1-m14 | 12-11 02:45 | 70309 | 70662 | 12-10 17:01 | 16/16 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` | differs | g1-server | 12-11 02:43 | 6217 | 7221 | 12-10 16:02 | 15/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs` | differs | g1-server | 12-11 02:43 | 34130 | 34246 | 12-10 22:46 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/📖️texts/refusals.json` | differs | g1-server | 12-11 02:43 | 22079 | 22493 | 12-10 16:15 | 4/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json` | differs | g1-server | 12-11 02:43 | 4460 | 4493 | 12-10 17:00 | 1/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` | differs | g1-server | 12-11 02:43 | 23913 | 23619 | 12-10 17:01 | 7/9 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🧫️fixtures/reclaim-contender.ts` | differs | g1-server | 12-11 02:43 | 283 | 275 | 12-10 17:22 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:43 | 37036 | 37682 | 12-10 17:00 | 7/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` | differs | g1-server | 12-11 02:43 | 39859 | 40666 | 12-10 17:00 | 11/3 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/💽️disk/🟦️.ts` | differs | g1-server | 12-11 02:43 | 17577 | 19301 | 12-10 17:01 | 16/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🖼️image-slack/🟦️.ts` | differs | g1-server | 12-11 02:43 | 12742 | 14181 | 12-10 17:01 | 15/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts` | differs | g1-server | 12-11 02:40 | 82029 | 82188 | 12-10 12:53 | 1/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🧬️schema/🔣️.json` | identical | g1-server | 12-11 02:43 | 38234 | 38234 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🔌️real/🟦️.ts` | identical | g1-server | 12-11 02:43 | 30298 | 30298 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🔄️stale-daemon/🟦️.ts` | identical | g1-server | 12-11 02:43 | 6127 | 6127 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧺️fleet-collect/🖼️cache-images/🟦️.ts` | identical | g1-server | 12-11 02:43 | 10644 | 10644 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔣️.json` | identical | g1-server | 12-11 02:40 | 21924 | 21924 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts` | identical | g1-server | 12-11 02:43 | 50984 | 50984 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧠️heap/🟦️.ts` | identical | g1-server | 12-11 02:43 | 592 | 592 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🛰️plan/🟦️.ts` | identical | g1-server | 12-11 02:43 | 30042 | 30042 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🔄️reload/🔖️equivalent/🟦️.ts` | identical | g1-server | 12-11 02:43 | 2094 | 2094 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🔣️.json` | differs | g1-server | 12-11 02:40 | 28111 | 28223 | 12-10 13:17 | 1/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🟦️.ts` | differs | g1-server | 12-11 02:43 | 43989 | 45479 | 12-10 13:28 | 19/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️vitest/🟦️.ts` | differs | g1-server | 12-11 02:43 | 12838 | 14206 | 12-10 13:01 | 15/3 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/🦀️.rs` | differs | g1-server | 12-11 02:43 | 33137 | 33387 | 12-10 13:03 | 2/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts` | differs | g1-m14 | 12-11 03:05 | 83848 | 87055 | 12-10 13:25 | 39/10 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:43 | 41918 | 42314 | 12-10 13:03 | 11/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts` | differs | g1-server | 12-11 02:40 | 41554 | 41707 | 12-10 13:11 | 2/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🐍️oracle/🐍️.py` | differs | g1-server | 12-11 03:07 | 14642 | 14761 | 12-10 13:03 | 2/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🧫️fixtures/🔣️.json` | differs | g1-server | 12-11 03:05 | 21917 | 23064 | 12-10 13:03 | 148/17 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:43 | 32221 | 32569 | 12-10 13:16 | 3/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🟦️.ts` | differs | g1-server | 12-11 02:43 | 32876 | 33083 | 12-10 13:03 | 3/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts` | differs | g1-server | 12-11 02:43 | 79719 | 79800 | 12-10 22:46 | 3/3 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts` | identical | g1-server | 12-11 02:43 | 34041 | 34041 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts` | differs | g1-server | 12-11 02:43 | 3547 | 4227 | 12-10 09:20 | 3/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts` | identical | g1-server | 12-11 02:43 | 1860 | 1860 | 12-10 09:20 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:41 | 7490 | 7396 | 12-10 09:20 | 3/6 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/♿️accessible/🧪️tests/🔣️.json` | differs | g1-server | 12-11 02:43 | 8229 | 9249 | 12-11 01:29 | 36/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/♿️accessible/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:43 | 2477 | 2818 | 12-11 01:29 | 3/1 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/♿️accessible/🟦️.ts` | differs | g1-server | 12-11 02:40 | 9485 | 9885 | 12-11 01:29 | 6/4 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/📖️texts/🔣️.json` | differs | g1-server | 12-11 02:43 | 999 | 1138 | 12-10 13:00 | 1/0 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🧪️tests/🟦️.ts` | differs | g1-server | 12-11 02:43 | 8888 | 14069 | 12-11 01:30 | 67/2 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🧬️schema/🔣️.json` | differs | g1-server | 12-11 02:43 | 7740 | 8989 | 12-11 01:29 | 45/3 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts` | differs | g1-server | 12-11 02:40 | 14942 | 17500 | 12-11 01:29 | 33/8 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts` | differs | g1-server | 12-11 02:43 | 7645 | 6276 | 12-10 22:14 | 15/29 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` | identical | g1-m03 | 12-11 02:59 | 96504 | 96504 | 12-10 10:13 |  |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs` | differs | g1-server | 12-11 02:50 | 18156 | 20006 | 12-10 16:15 | 27/0 |
| `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧪️tests/📦️publication/🟦️.test.ts` | differs | g1-server | 12-10 16:49 | 5180 | 5176 | 12-10 12:53 | 1/1 |
| `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock` | differs | g1-server | 12-11 03:07 | 735088 | 735154 | 12-10 13:28 | 2/0 |
| `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🎚️config/🟦️.ts` | differs | g1-server | 12-11 03:01 | 5874 | 5870 | 12-10 12:53 | 1/1 |
| `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧠️semio/📦️publication/🟦️.ts` | differs | g1-server | 12-11 02:44 | 1940 | 1068 | 12-10 12:53 | 2/6 |
| `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🏗️builder/🌐️vite/🟦️.ts` | differs | g1-server | 12-11 03:04 | 822 | 863 | 12-10 22:45 | 1/0 |
| `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧬️schema/🔣️.json` | differs | g1-server | 12-11 03:01 | 294 | 335 | 12-10 22:45 | 3/1 |
| `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json` | differs | g1-server | 12-11 03:04 | 2841 | 5591 | 12-10 13:02 | 39/0 |
| `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧮️matrix/🔣️.json` | differs | g1-server | 12-11 02:39 | 2910 | 17476 | 12-11 01:30 | 589/4 |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock` | identical | g1-server | 12-11 03:01 | 300335 | 300335 | 12-10 18:41 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📖️dictionary/Cargo.lock` | identical | g1-server | 12-11 03:01 | 331151 | 331151 | 12-10 19:57 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim/Cargo.lock` | identical | g1-server | 12-11 03:01 | 331156 | 331156 | 12-10 20:05 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧠️logic/Cargo.lock` | identical | g1-server | 12-11 03:01 | 331136 | 331136 | 12-10 19:36 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/Cargo.lock` | identical | g1-server | 12-11 03:01 | 331148 | 331148 | 12-10 19:15 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/Cargo.lock` | identical | g1-server | 12-11 03:01 | 224478 | 224478 | 12-10 19:02 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list/Cargo.lock` | identical | g1-server | 12-11 03:01 | 331133 | 331133 | 12-10 19:28 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/Cargo.lock` | identical | g1-server | 12-11 03:01 | 331156 | 331156 | 12-10 20:15 |  |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📝️text/Cargo.lock` | identical | g1-server | 12-11 03:01 | 331133 | 331133 | 12-10 19:49 |  |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock` | differs | g1-server | 12-11 03:01 | 246614 | 245914 | 12-10 08:49 | 0/29 |
| `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🏗️assembly/🦀️.rs` | differs | g1-server | 12-11 03:04 | 55878 | 55933 | 12-10 14:29 | 4/3 |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧾️artifact-declaration/🦀️.rs` | identical | g1-server | 12-11 03:04 | 4010 | 4010 | 12-10 14:29 |  |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🦀️.rs` | differs | g1-server | 12-11 03:01 | 56489 | 56468 | 12-10 14:29 | 1/1 |
| `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock` | differs | g1-server | 12-11 03:01 | 400449 | 401471 | 12-10 20:45 | 38/0 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/end-to-end-verification-2026-12-09.md` | differs | g1-server | 12-11 02:45 | 36648 | 36662 | 12-10 03:20 | 3/5 |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/browser-handoff-dec09.md` | identical | g1-server | 12-11 02:45 | 9231 | 9231 | 12-10 03:10 |  |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/publication-dec09-current.md` | identical | g1-m08 | 12-11 02:49 | 6629 | 6629 | 12-10 03:10 |  |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/📓️status-and-velocity.md` | differs | g1-server | 12-11 02:51 | 31282 | 32491 | 12-10 03:19 | 7/0 |

### (a) 237 new-local-only paths
Listed in `files-since-0300.txt` minus the (c) paths above; no store entry exists. Safe to publish. 7 files changed after the backup tar was taken (`fleet-convergence-after-backup.list`, all cache files).

## 2. Undo assessment

Running daemon code is snapshot `5f69e6235a8d`, started Dec 10 14:54. A newer snapshot upgrade is `exhausted` (`.cache/f/newer-code.json`: self-check failed, `createBoundedReadV1` not found). Differences between running snapshot and worktree touch only `replica/🟦️.ts` (boot and code sharing), `tiers/🟦️.ts` (`staleContentVerdictV1`, chmod) and `quarantine`; `materialise` and `attest` are byte-identical. Attest publishes `publishCode` 2, floor `minimumPublishCode` 2 (`tiers/🧬️schema/🔣️.json:316`), so the undo is not blocked by the floor.

Quoted deciding lines (`replica/🟦️.ts`): fence `return {level:level||truncated,touched,truncated};` (1910); storm gate `if(unknown.length<=stormThreshold)return true; ... takeOverRegistersV1` (1262-1269, threshold 1000); queue skip `else if(replica.queue.has(entry.path))slice.splice(index,1);` (2026); base `base=current?.operation==="put"?current.sha256!:null` (2056); stale-base `staleBaseVerdictV1` (`tiers` 447-448): `return baseHlcMs!==null&&mtimeMs+slackSeconds*1000<baseHlcMs&&mtimeMs+horizonSeconds*1000>=nowMs?"stale":"publish"`.

Verdict: after unpark the full scan walks the tree. Paths that the store holds newer and that sit in the 355,945-event queue are skipped by the queue check, so they are not republished. Paths with no queue entry and no register base get `base=null`/store sha as the current store version, and `staleBaseVerdictV1` returns `publish` when the base hlc is null, so the guard does NOT protect them. The 3,436 worktree files that the queue would overwrite are older than the store: inbound apply takes the `olderCopyV1` branch (`materialise` 125-127, 346-351), keeps the local bytes in `.cache/f/lost` (cap 2000 entries, so 1,436+ would be dropped from lost) and installs the store version. `mergeLocal` (144-153) needs a register base, which is absent, so it falls through to `holdBack` (437-438): local kept, published on top, store bytes to lost and the conflict ledger. Worktree held-back count measured by `queue2`: 0; overwrites: 3,436 (3,292 equal HEAD, 144 differ from HEAD, of which 121 are already in the backup lists and 23 are not: `fleet-convergence-overwrites-not-in-backups.list`, 333,520 bytes).

## 3. Cause of "HEAD content over the uncommitted tiers file"

Segment 114 of g1-m02 holds 52 non-`.git` puts at Dec 10 03:08-03:21; 51 carry exactly the Git HEAD blob sha with `base` set to the previous store sha, while the disk mtimes were Dec 9 (older than the store versions). That is the republish storm of HEAD content over newer store content that the coordinator flagged. The register was empty after the earlier `compacted stage:book`, so the stale-base guard had no base to compare, and the storm check only fires above 1000 unknown paths. The running (older) `staleContentVerdictV1` lacks the `base===predecessor` and ordering conditions that the worktree version has (diff above), so the one-shot quarantine is looser than the current source. The exact tiers-file overwrite event is not retained in the journal (history grep found nothing); no git restore or reset path exists in the tiers module, and `BLOCKED_GIT_VERBS` (`hooks/tool-policy/🦀️.rs:240`) blocks checkout, reset, restore, stash for agents. Whether the current code still does it: the worktree code adds `base===predecessor`, but the loss of the register base is not fixed by it; confidence moderate.

## 4. Recommended sequence

1. g1-m02 (here, no daemon action): verify the backup tarball (`tar -tf` 439 entries ok) and add the 23 not-in-backup overwrite paths: `tar -cf ~/semio-g1-m02-setup/backup-unpublished-20261211/overwrites-extra.tar -T fleet-convergence-overwrites-not-in-backups.list` (run from the worktree root).
2. g1-server (coordinator): `repo replica retire g1-m02 --undo`.
3. g1-m02: watch `repo replica status` until the queue of 355,945 drains; do not edit the 144 locally different overwrite paths meanwhile.
4. After drain, per class: 237 (a): they publish unchanged. 75 identical (c): nothing to do. 91 HEAD==store (c): apply the local diff from the backup tar onto the new store content and save. 34 proxy-(b): `git merge-file -p local HEAD-blob store-version` (base = `git cat-file blob HEAD:path`); clean ones save, conflicts hand-edit. 2 untracked: manual.

## Post-backup edits to listed paths (2026-12-11)

The store-replacement stall fix lives in files listed in `fleet-convergence-overwrites.list` (worker 🦀️.rs, session-admission, authority admission). Waiting for the rejoin would block the goal, so these edits are allowed.

- **Ledger:** every listed file edited after the 2026-12-11 backups is appended to `fleet-convergence-post-backup-edits.list`.
- **Rejoin:** those files are merged three-way (local, HEAD, store) like the 34-file class. They are never re-applied blindly, and never overwritten by inbound applies without the merge.
