# Set-aside edits of the repo tools

Read on 29 December 2026: 253 edits of 194 files from `lost-read-repo.json`. No compiler and no tests ran.

Method: each text was compared with the journal version it was made on, with live, with every waiting stage and by its new names. Verdicts for large families rest on the names live has, not on reading every line.

## Faults today that a lost edit explains

| Fault | Edit | State |
|---|---|---|
| A snapshot lane holding a link lets the capture write, rename or delete in the live tree | m08 be381a23 `build/📸️snapshot` | joined |
| A cache partition used inside another gets no overflow clean-up; queued maintenance is refused there | m03 de61c658 budget opening store | joined |
| A file changing while read gets a wrong digest recorded and memoised in the unit cache | m08 8b768805 unit-cache store | digest part joined; the refresh of restored outputs needs restorePackedCasFileV1 (m08, unsent) |
| A stalled service start says phase "?"; its live test fails | m03 b8932c62 resident client | joined |
| Fleet status has no totals; its live test fails | m03 270a3436, 4e969bdd | joined |
| A refusal because the asking process exited has no handling; its live test fails | m03 6c16cc5e | not joined: the producing half is nowhere |
| A fleet unit claim or wait can outlast every limit | m08 f8079213 | not joined |

## Stage `set-aside-repo-ts-stage`

| File | From | Fault or reason |
|---|---|---|
| 🏗️build/📸️snapshot/🟦️.ts | m08 be381a23 | A snapshot lane that holds a link lets the capture write, rename or delete through it into the live tree. |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts | m03 de61c658 | A cache partition used inside another one gets no overflow clean-up, and queued maintenance is refused inside any other partition. |
| ⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts | m08 8b768805 | A file that changes while it is read is recorded and memoised under a digest of bytes it no longer has; unit entries then restore or match wrongly. |
| 🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs | m03 b8932c62 | A start that stalls in an activity reports phase "?"; the live stall-phase test imports the missing function. |
| 🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.d.mts | m03 b8932c62 | Declaration of the same function. |
| 🏗️build/🚢️fleet-status/🖥️hosts/📇️summary/🟦️.ts | m03 270a3436 | The fleet has no totals over its hosts; the live summary test imports three names that do not exist. Lands after m03-bring-framework-stage (quantity module). |
| 🏗️build/🚢️fleet-status/🖥️hosts/🧬️schema/🔣️.json | m03 4e969bdd | Schema of the same totals. |

Order: the summary lands after m03-bring-framework-stage (`⚙️runtime/🗣️language/🔢️quantity`). The snapshot file needs the text key `snapshot.path-leaves-lane` and the test `🔗️linked-parent`, both in m08-bring-repo-library-stage, whose own snapshot text is held: land both together.

## Count

named only: 27, real, Rust: listed: 16, real, joined: 6, real, not joined: 9, superseded: 43, there: 42, unsure: 110

## Every edit

Groups are edits of one machine within the same minutes. Files edited on several machines stand side by side.

| File | Edits (machine, text, day and time: verdict) |
|---|---|
| ⌨️cli/🚪️entrypoint/🦀️.rs | m03 fe7eb875 27 02:02: real, Rust: listed [1] |
| 🎛️dashboard/🖥️terminal/🧱️core/📦️packages/🦀️rust/Cargo.toml | m03 4640af9f 27 01:59: real, Rust: listed [1] |
| ⚡️caching/☁️stage-fleet/🟦️.ts | m22 794a4681 29 02:34: there [2] |
| ⚡️caching/☁️stage-fleet/🧪️tests/🟦️.ts | m01 e97f629a 28 10:19: unsure [3]; m22 d0312744 29 02:34: there [2] |
| ⚡️caching/🌐️vite/📥️inputs/🟦️.ts | m17 3704c8cd 28 09:34: unsure [4]; m22 977202b1 29 02:34: there [2] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/⚙️ports.ts | m17 2e2b5f0d 27 01:38: superseded [5]; m03 29bb3ce0 27 02:02: unsure [6] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🟦️.ts | m17 2c5846e8 28 11:51: superseded [5] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🧪️tests/empty.json | m15 76f997af 28 12:19: superseded [7]; m01 cee3b245 28 12:20: superseded [7]; m22 f72fd730 29 02:34: unsure [8] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🧪️tests/empty.test.ts | m15 ead0d09c 28 12:19: superseded [7]; m01 77758089 28 12:20: superseded [7]; m22 7aa3e8d9 29 02:34: there [2] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🧪️tests/🟦️.json | m17 f73e1da9 28 11:51: superseded [5] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🧪️tests/🟦️.test.ts | m17 51fd3cfb 28 11:51: superseded [5] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/🧹️empty.ts | m15 b0dec8d1 28 12:19: superseded [7]; m17 6f424bd1 28 12:19: superseded [7]; m01 2c2d22a3 28 12:20: superseded [7]; m22 fe542a03 29 02:34: there [2] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔒️usage.ts | m03 9e60e68b 27 02:02: superseded [9] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.json | m20 814cc55d 27 10:29: unsure [10]; m15 814cc55d 28 06:33: unsure [10] |
| ⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.schema.json | m20 8e213242 27 10:29: there [11]; m15 8e213242 28 06:32: there [11] |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts | m03 de61c658 27 02:02: real, joined [12] |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🟦️.ts | m20 65cd8616 27 03:22: superseded [13] |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/📉️pressure.json | m20 e0c8eba2 27 10:29: superseded [13]; m15 e0c8eba2 28 06:31: superseded [13] |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/🟦️.ts | m20 49961c65 27 03:22: superseded [13] |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🟦️.ts | m20 b18faa51 27 03:22: superseded [13] |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🔏️admission/👷️closure-worker-session/🟦️.ts | m03 0b12bf5a 27 02:02: unsure [14] |
| ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json | m20 ba85fd03 27 03:22: superseded [13] |
| ⚡️caching/💾️storage/🧾️ledger/📖️texts/🔣️.json | m20 52a76f38 27 04:29: unsure [15] |
| ⚡️caching/📦️artifacts/👓️reading/📚️group/🎫️generation/🟦️.ts | m15 1dc0642e 28 10:23: there [2]; m03 1dc0642e 29 00:11: there [2]; m22 1dc0642e 29 02:34: there [2] |
| ⚡️caching/📦️artifacts/👓️reading/📚️group/🎫️generation/🧬️schema/🔣️.json | m15 1b48747d 28 10:23: there [2]; m03 1b48747d 29 00:11: there [2]; m22 1b48747d 29 02:34: there [2] |
| ⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts | m02 0e20a532 28 08:42: there [16] |
| ⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts | m03 356276ee 27 02:02: unsure [17] |
| ⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.json | m03 f132058c 27 02:02: unsure [10] |
| ⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.test.ts | m03 a3483439 27 02:02: unsure [10] |
| ⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🟦️.ts | m01 5029cfb9 28 20:52: unsure [18] |
| ⚡️caching/🚀️bootstrap/🛰️fleet-fetch/📦️install/🧪️tests/🟦️.ts | m01 43425a83 28 20:52: unsure [18] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🧪️tests/🟦️.ts | m01 4691cf5f 28 21:20: unsure [3] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🕳️loss/🟦️.ts | m01 db38c72b 27 04:40: unsure [19] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🕳️loss/🧪️tests/🟦️.test.ts | m01 636bc8c8 28 18:39: unsure [19] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts | m08 8b768805 29 04:51: real, joined [12] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📥️adopt/🟦️.ts | m08 90c319f5 29 04:51: there [20] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🟦️.ts | m08 f8079213 27 19:22: real, not joined [21] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🟦️.ts | m06 19b7b953 27 05:20: superseded [22] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🧪️tests/🔣️.json | m06 7fb92355 27 08:16: superseded [22] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🧪️tests/🟦️.ts | m06 837c1d4e 27 08:16: superseded [22] |
| ⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🧬️schema/🔣️.json | m06 f02a2fff 27 05:20: superseded [22] |
| 🎛️commands/🗂️registry/🔣️.json | m03 b1557988 27 01:59: unsure [23] |
| 🎛️commands/🚀️release/🟦️.ts | m22 4cc18968 29 02:34: there [2] |
| 🎛️commands/🛠️dev/🌐️browser-assets/🟦️.ts | m20 b022b99b 26 23:34: superseded [24]; m11 e40e7a91 27 01:58: superseded [24] |
| 🎛️commands/🛠️dev/🌐️browser-assets/🧪️tests/🟦️.test.ts | m11 7a8322e4 28 10:28: unsure [25] |
| 🎛️commands/🛠️dev/🌐️browser-describe/🟦️.ts | m17 25c94d2c 27 07:39: unsure [26]; m22 b619cdf3 29 02:34: there [2] |
| 🎛️commands/🛠️dev/🌐️browser-describe/🧬️schema/🔣️.json | m17 eaf89d29 27 07:39: unsure [27] |
| 🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts | m06 aac21c81 28 15:56: unsure [28]; m15 b6eeab76 28 15:56: there [29]; m11 b6eeab76 28 21:24: there [29]; m03 b6eeab76 29 00:11: there [29]; m22 b6eeab76 29 02:31: there [29] |
| 🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🔣️.json | m06 6ff431e0 28 15:54: unsure [30] |
| 🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🧪️tests/🟦️.test.ts | m06 45f05982 28 13:44: unsure [30]; m01 0e625f5b 28 15:56: unsure [30] |
| 🎛️commands/🛠️dev/🌐️browser-site/📋️plan/🧪️tests/🔣️.json | m06 1a59e3f3 28 16:07: unsure [31]; m01 770cf71d 28 16:08: unsure [31] |
| 🎛️commands/🛠️dev/🌐️browser-site/📋️plan/🧬️schema/🔣️.json | m06 6c49b6c8 28 16:06: unsure [31] |
| 🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts | m15 0209d9b7 28 13:44: there [29]; m06 9ee1b77b 28 15:53: unsure [30]; m22 e3b244b4 29 02:31: unsure [30] |
| 🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🟦️.ts | m15 888b2702 28 13:13: unsure [32]; m03 81922f49 28 13:31: unsure [32]; m06 ce8f014f 28 14:12: unsure [32] |
| 🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🧪️tests/🔣️.json | m15 072af252 28 13:13: there [33]; m01 4693a000 28 13:14: unsure [32]; m06 c9260f11 28 14:12: unsure [32] |
| 🎛️commands/🛠️dev/🌐️browser-site/🧭️selection/🧪️tests/🟦️.test.ts | m15 19ba80ce 28 13:13: unsure [32]; m06 58cdaa0f 28 14:12: unsure [32] |
| 🎛️commands/🛠️dev/🌐️browser-tools/🟦️.ts | m11 1845890f 28 10:28: unsure [34] |
| 🎛️commands/🛠️dev/🌐️browser-tools/🧪️tests/🔣️.json | m11 e3b601df 28 10:28: unsure [25]; m22 392b0123 29 02:34: there [2] |
| 🎛️commands/🛠️dev/🌐️browser-tools/🧪️tests/🟦️.test.ts | m11 bef35b9b 28 21:27: unsure [25]; m22 6e0d5042 29 02:34: there [2] |
| 🎛️commands/🛠️dev/🌐️browser-tools/🧬️schema/🔣️.json | m11 f4270129 27 11:00: there [11] |
| 🎛️commands/🛠️dev/🌱️birth/🌐️browser/🧪️tests/🔣️.json | m15 cf17ecb5 28 14:14: unsure [26]; m11 afb03b0d 28 21:27: unsure [26] |
| 🎛️commands/🛠️dev/🌱️birth/🌐️browser/🧪️tests/🟦️.test.ts | m02 201b72f9 28 12:19: unsure [35]; m22 bcbc8d4c 29 02:34: there [2] |
| 🎛️commands/🛠️dev/🌱️birth/🌐️browser/🧬️.json | m06 71967115 27 06:47: unsure [30] |
| 🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts | m06 46b00363 27 04:00: unsure [36] |
| 🎛️commands/🛠️dev/🌱️birth/🟦️.ts | m03 1d64f129 27 02:02: unsure [37] |
| 🎛️commands/🛠️dev/🎮️playground/🟦️.ts | m06 447ba335 27 03:59: unsure [17] |
| 🎛️commands/🛠️dev/🎮️playground/🧩️demand/🧪️tests/📸️revision-boundary.json | m20 c6ad66f1 27 10:29: unsure [38] |
| 🎛️commands/🛠️dev/📖️texts/🔣️.json | m06 a2fe07c3 28 11:38: unsure [39] |
| 🎛️commands/🛠️dev/🚦️preflight/module-paths.ts | m17 ac7df94e 27 06:48: unsure [10] |
| 🎛️commands/🛠️dev/🚦️preflight/🚪️gate/🟦️.ts | m17 cc0d8b8c 27 09:41: unsure [10] |
| 🎛️commands/🛠️dev/🟦️.ts | m03 186e4026 27 01:54: unsure [40] |
| 🎛️commands/🧹️code-style/🦀️.rs | m03 0ac2732e 27 02:02: real, Rust: listed [1] |
| 🏃️process/🕸️wasm/🔣️policy/🟦️.ts | m06 85040123 27 02:57: unsure [10] |
| 🏃️process/🟦️.ts | m03 67aaf72f 27 01:57: unsure [41] |
| 🏃️process/🦀️cargo/📸️retained-check/🧪️tests/diagnostic.json | m20 6d45ef4f 27 10:29: unsure [38]; m15 6d45ef4f 28 06:28: unsure [38] |
| 🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests/🦀️.rs | m08 461da515 27 15:10: real, Rust: listed [1] |
| 🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs | m03 44bcc9a4 27 01:57: real, Rust: listed [1] |
| 🏃️process/🦀️cargo/🛤️native/🛰️broker/🦀️.rs | m03 fda6c640 27 01:54: real, Rust: listed [1] |
| 🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🦀️.rs | m03 a294333e 27 01:54: real, Rust: listed [1] |
| 🏗️build/⌨️command/🦀️cargo/📥️request/🦀️.rs | m03 153663a1 27 02:02: real, Rust: listed [1] |
| 🏗️build/⌨️command/🦀️cargo/📥️request/🧪️tests/🦀️.rs | m03 07d4e216 27 02:02: real, Rust: listed [1] |
| 🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs | m03 c23a07cf 27 01:57: real, Rust: listed [1] |
| 🏗️build/⏯️steps/🟦️.ts | m22 a428806a 29 02:30: superseded [42] |
| 🏗️build/⚙️operations/🔣️catalog.json | m03 4358c0fe 27 02:02: unsure [43] |
| 🏗️build/🌐️remote-cache/📏️sizing/🟦️.ts | m03 2e3eda0d 27 02:02: unsure [6] |
| 🏗️build/🌐️remote-cache/🖥️server/🟦️.ts | m03 5a68ac3a 27 01:59: unsure [44] |
| 🏗️build/🌐️remote-cache/🖥️server/🧪️tests/🟦️.ts | m03 88d972ec 27 02:02: unsure [45] |
| 🏗️build/🌐️remote-cache/🛰️fleet/🚧️refusal/🟦️.ts | m06 050a2d84 27 03:11: superseded [46] |
| 🏗️build/🌐️remote-cache/🛰️fleet/🚧️refusal/🪞️store-read/📣️notice/🧪️tests/🟦️.ts | m22 3a86d047 29 02:34: there [2] |
| 🏗️build/🌐️remote-cache/🛰️fleet/🚧️refusal/🪞️store-read/🧪️tests/🟦️.ts | m06 2cb54645 27 08:16: unsure [10] |
| 🏗️build/🌐️remote-cache/🛰️fleet/🧪️tests/🟦️.ts | m06 8f8bbd17 27 03:11: superseded [46] |
| 🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🧪️tests/🟦️.ts | m03 4c26f258 27 02:02: unsure [47] |
| 🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts | m03 81c9e756 27 02:02: unsure [47] |
| 🏗️build/🌐️remote-execution/🗄️content/🟦️.ts | m17 67019db9 27 10:52: unsure [48] |
| 🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts | m03 5912ddb0 27 01:57: unsure [49] |
| 🏗️build/🌐️remote-execution/🗓️scheduler/🧪️tests/🧊️cooldown/ingress-refusal.json | m11 5e1bea3c 28 21:27: unsure [25] |
| 🏗️build/🌐️remote-execution/🚀️offload/📜️action/🟦️.ts | m17 2d80d94e 28 22:21: real, not joined [50] |
| 🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json | m03 51664330 27 01:54: unsure [51]; m20 f41f686b 28 12:02: unsure [51] |
| 🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts | m08 4f8e4457 27 10:54: unsure [52] |
| 🏗️build/🌐️remote-execution/🛰️sidecar/🟦️.ts | m03 319103cd 27 01:59: superseded [53] |
| 🏗️build/🌐️remote-execution/🛰️sidecar/🧬️schema/🔣️.json | m03 0244c710 27 02:02: superseded [53] |
| 🏗️build/🌡️host-capacity/🟦️.ts | m03 c8ad7d29 27 01:54: named only [54] |
| 🏗️build/🌡️host-capacity/🧪️tests/📈️unit-growth/🟦️.ts | m08 c0eb0ea9 27 23:29: there [20] |
| 🏗️build/🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts | m03 a9d7198d 27 02:02: unsure [27] |
| 🏗️build/🎚️mode/🦀️profile/🦀️.rs | m03 c3f87fd6 27 02:02: real, Rust: listed [1] |
| 🏗️build/🎚️mode/🦀️profile/🧪️tests/🦀️rust/🦀️.rs | m03 84ef4103 27 02:02: real, Rust: listed [1] |
| 🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json | m06 a3ba82e0 27 03:02: unsure [43] |
| 🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts | m03 fc111b48 27 01:59: unsure [55]; m01 940bd560 29 04:08: unsure [56] |
| 🏗️build/🏛️sealed/🟦️.ts | m01 69a347b4 29 04:08: unsure [56] |
| 🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts | m03 80a39727 27 02:02: unsure [55] |
| 🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts | m03 2ca72480 27 02:02: superseded [57] |
| 🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.mjs | m03 3de8f401 27 02:02: named only [54] |
| 🏗️build/🏡️resident/🏛️service/🧯️failure/🟨️.mjs | m03 6c16cc5e 27 02:02: unsure [58] |
| 🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs | m03 b8932c62 27 02:02: real, joined [12] |
| 🏗️build/🏡️resident/🧪️tests/🔀️supersession-drain/🔣️.json | m03 64ac36f7 27 02:02: unsure [10] |
| 🏗️build/🏡️resident/🧪️tests/🪞️snapshot-missing-module/retry-cases.json | m20 88dc2cc6 27 10:29: unsure [38] |
| 🏗️build/🏡️resident/🧬️schema/🔣️.json | m03 be0507b6 27 02:02: unsure [17] |
| 🏗️build/📥️caller/🎯️flow-task/📬️receipt/📁️record/🟦️.ts | m01 c9ad6e50 28 18:15: unsure [32] |
| 🏗️build/📥️caller/🎯️flow-task/🟦️.ts | m17 9296a679 28 16:41: unsure [59] |
| 🏗️build/📥️caller/🎯️flow-task/🧪️tests/flow-publication.json | m01 99fa99e3 28 19:06: there [11] |
| 🏗️build/📥️caller/🎯️flow-task/🧪️tests/held.test.ts | m11 bacd22de 28 21:24: unsure [32] |
| 🏗️build/📥️caller/🎯️flow-task/🧪️tests/🔗️dependencies.json | m01 d42fb288 28 18:15: unsure [32] |
| 🏗️build/📥️caller/🎯️site-task/🧪️tests/🟦️.test.ts | m01 76bf3f5c 28 18:13: unsure [10] |
| 🏗️build/📥️caller/🎯️static-dispatch/🟦️.ts | m15 fd088ff8 28 10:42: there [29]; m03 6bcbbf30 29 00:11: unsure [59] |
| 🏗️build/📥️caller/🎯️static-task/🟦️.ts | m15 a5215844 28 13:44: unsure [28] |
| 🏗️build/📸️snapshot/🟦️.ts | m03 34df02ba 27 02:02: real, not joined [60]; m08 be381a23 28 18:52: real, joined [12] |
| 🏗️build/📸️snapshot/🧪️tests/🟦️.ts | m03 e2c56d71 27 02:02: real, not joined [60] |
| 🏗️build/🔣️policy.json | m03 d1bea660 27 02:02: unsure [51] |
| 🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🟦️.ts | m20 a19a8e5d 28 18:12: there [2]; m01 a19a8e5d 28 18:13: there [2]; m11 a19a8e5d 28 21:23: there [2]; m22 a19a8e5d 29 02:31: there [2] |
| 🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🧪️tests/🟦️.test.ts | m01 211b2dbe 28 19:46: unsure [61] |
| 🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🧬️schema/🔣️.json | m15 e71d6dbf 28 16:02: there [33]; m01 e71d6dbf 28 16:03: there [33] |
| 🏗️build/🔧️tools/🐙️semio/🟦️.ts | m03 985b57b0 27 02:14: unsure [10] |
| 🏗️build/🔬️test-file/🧬️schema/🔣️.json | m03 f012d691 27 01:49: unsure [62] |
| 🏗️build/🕸️graph/🏭️native-producer/🧪️tests/🦀️.rs | m03 82984c85 27 02:02: real, Rust: listed [1] |
| 🏗️build/🕸️graph/📁️workspace/🟦️.ts | m11 2aff1801 28 21:27: there [63] |
| 🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🎯️release-source.mjs | m17 114732d1 26 18:46: unsure [62]; m15 0523b2c3 26 22:30: unsure [62] |
| 🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs | m01 d7b824fd 28 10:28: unsure [64] |
| 🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🧪️release-source.json | m20 d12f090b 27 03:27: unsure [10] |
| 🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🧪️release-source.test.ts | m20 c6cd7c3f 27 03:29: unsure [65]; m11 1df74ec2 28 21:27: there [66] |
| 🏗️build/🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs | m03 55eb39c6 27 02:02: real, not joined [67] |
| 🏗️build/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs | m03 6eecb79c 27 02:02: real, not joined [67] |
| 🏗️build/🕸️graph/📥️inference/🧪️tests/💾️cache/🟦️.ts | m03 0482599f 27 02:02: real, not joined [67] |
| 🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🧪️tests/🧾️content-key/🟦️.ts | m08 3eddc965 27 09:54: there [20] |
| 🏗️build/🕸️graph/📥️load/🟦️.ts | m03 02f3df11 27 02:02: real, not joined [67]; m15 80147caf 28 08:25: real, not joined [68] |
| 🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧩️segments/🟦️.ts | m11 b0948c70 28 21:27: superseded [69] |
| 🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🔣️lookup.json | m20 35523065 27 10:29: unsure [10]; m15 35523065 28 06:27: unsure [10] |
| 🏗️build/🕸️graph/🗜️codec/🟨️.d.mts | m20 092ecb46 26 18:30: superseded [7]; m17 976e33b8 26 18:31: superseded [7]; m22 5672f945 29 02:34: there [2] |
| 🏗️build/🕸️graph/🗜️codec/🟨️.mjs | m20 bf220308 26 18:29: superseded [7]; m17 f226758d 26 18:29: superseded [7]; m15 77a2ff12 28 06:42: superseded [7]; m22 612be3aa 29 02:34: there [2] |
| 🏗️build/🕸️graph/🚪️admission/💰️budget/🧪️tests/🟦️.ts | m20 cf5beb4d 27 09:57: unsure [70] |
| 🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🔣️.json | m20 3e8096a0 27 15:16: unsure [71]; m15 3e8096a0 28 06:18: unsure [71] |
| 🏗️build/🚉️land/⌨️command/🟦️.ts | m03 d9ff464c 27 02:02: superseded [72] |
| 🏗️build/🚉️land/📖️texts/🔣️.json | m03 d805be77 27 02:02: unsure [73] |
| 🏗️build/🚉️land/🟦️.ts | m03 20d6f486 27 02:02: superseded [72] |
| 🏗️build/🚉️land/🧪️tests/🟦️.ts | m03 04a85f46 27 02:02: unsure [73] |
| 🏗️build/🚉️land/🧬️schema/🔣️.json | m03 23e9b926 27 02:02: unsure [73] |
| 🏗️build/🚉️land/🧭️flow/🟦️.ts | m03 acf217e2 27 02:02: unsure [73] |
| 🏗️build/🚢️fleet-status/🖥️hosts/📇️summary/🟦️.ts | m03 270a3436 27 02:02: real, joined [12] |
| 🏗️build/🚢️fleet-status/🖥️hosts/🟦️.ts | m03 d0ff33ab 27 02:02: unsure [74] |
| 🏗️build/🚢️fleet-status/🖥️hosts/🧬️schema/🔣️.json | m03 4e969bdd 27 02:02: real, joined [12] |
| 🏗️build/🚧️limits/🦀️crates/🟦️.ts | m17 049fe477 27 04:29: unsure [10] |
| 🏗️build/🧬️schema/🚪️admission.json | m15 2a2b6cba 28 06:36: unsure [10] |
| 🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/namespace.json | m20 8289f171 27 15:16: unsure [71]; m15 8289f171 28 06:18: unsure [71] |
| 🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts | m03 1954023f 27 02:02: unsure [75] |
| 🗂️workspaces/🦀️cargo/🟦️.ts | m20 a5fa339b 27 16:14: superseded [76] |
| 📡️events/🗄️store/🦀️.rs | m17 926608ae 28 12:02: real, Rust: listed [1]; m01 dfaa9c83 28 12:02: real, Rust: listed [1] |
| 📡️events/🧪️tests/🔬️unit/🦀️.rs | m01 098df31c 28 12:02: real, Rust: listed [1] |
| 🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json | m03 f3d1e501 27 02:02: unsure [77] |
| 🚧️blockers/🗄️store/🟦️.ts | m17 a2c0272f 28 12:02: superseded [78]; m01 1c1964cb 28 12:02: superseded [78] |
| 🚧️blockers/🧪️tests/🔬️unit/🟦️.test.ts | m17 7320c656 28 12:02: superseded [78]; m01 dd5b6109 28 12:02: superseded [78] |
| 🤝️shared-worktree/🔁️replica/⌨️command/🟦️.ts | m03 b1756bca 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/⚙️engine/🧪️tests/🧫️fixtures/🩹️pending-restores.json | m06 d40799bf 27 05:26: named only [79] |
| 🤝️shared-worktree/🔁️replica/🏃️daemon/📖️texts/🔣️.json | m03 44adcc64 27 01:57: named only [79] |
| 🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs | m03 e7e52c58 27 01:57: named only [79] |
| 🤝️shared-worktree/🔁️replica/🏃️daemon/🧪️tests/🦀️.rs | m03 0d58fef1 27 01:57: named only [79] |
| 🤝️shared-worktree/🔁️replica/🏃️daemon/🧬️schema/🔣️.json | m03 6f8c4436 27 01:57: named only [79] |
| 🤝️shared-worktree/🔁️replica/💽️engine-persist/🦀️.rs | m03 38071291 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/📖️texts/🔣️.json | m03 a348fdbe 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/📣️conflicts/🔒️holds/🟦️.ts | m08 bb9f1bef 27 04:30: named only [79] |
| 🤝️shared-worktree/🔁️replica/🔄️engine-refresh/🔭️drift/🦀️.rs | m03 9ab96a8e 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/🔄️engine-refresh/🛬️follow/🦀️.rs | m03 9cc485b1 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/🔒️lock/🧪️tests/🦀️.rs | m03 a1d0dc32 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/🛬️engine-follow/🦀️.rs | m03 fc82919b 27 01:57: named only [79] |
| 🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts | m01 fb3285b7 29 04:18: named only [79] |
| 🤝️shared-worktree/🔁️replica/🟦️.ts | m03 8ea4dd2b 27 01:57: named only [79] |
| 🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.d.mts | m03 24d64b83 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs | m03 34391b1e 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json | m03 d9ac5df7 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts | m03 7a1b9479 27 02:02: named only [79] |
| 🤝️shared-worktree/🔁️replica/🩹️pending-restores/🟦️.ts | m06 3fcbd76c 27 05:54: named only [79] |
| 🤝️shared-worktree/🔁️replica/🩹️pending-restores/🧪️tests/🟦️.test.ts | m22 7a6eb527 29 02:31: named only [79] |
| 🤝️shared-worktree/🔁️replica/🩹️pending-restores/🧪️tests/🟦️.ts | m06 62b02588 27 08:27: named only [79] |
| 🤝️shared-worktree/🔁️replica/🩹️pending-restores/🧬️schema/🔣️.json | m06 7cd3a00d 28 18:15: named only [79] |
| 🤝️shared-worktree/🛡️resilience/🟦️.ts | m03 bcc4e91e 27 02:02: named only [79] |
| 🤝️shared-worktree/🛡️resilience/🧪️tests/🟦️.ts | m03 9b1b9c6a 27 02:02: named only [79] |

## Reasons

1. Rust/Cargo waits for the new sync program; live lacks the lines
2. in a waiting stage, not live yet: m22-sent
3. already listed as held by the bring package of m01 (machines differ)
4. already listed as held by the bring package of m08, m17 (machines differ)
5. live retires with `recoverable` and restart holds
6. statfs replaced by the native free-space reader; I found no fault it explains
7. m22's later text of the same file (m22-sent-stage)
8. live lacks it; waiting stages change the same file, e.g. m22-sent
9. live compilerStoreLockOwnerV1 compares process start times
10. live lacks it; not read closely enough to call
11. in a waiting stage, not live yet
12. see the stage table
13. live allows the newest scope and stops by an `enough` check (allowNewest, pins)
14. live lacks it; waiting stages change the same file, e.g. graph-closures-2
15. already listed as held by the bring package of m08, m12 (machines differ)
16. in a waiting stage, not live yet: m02-bring-repo-library
17. live lacks it; waiting stages change the same file, e.g. m08-bring-repo-library
18. diagnostic phase events; no fault
19. loss attribution; live's version differs in shape
20. in a waiting stage, not live yet: m08-bring-repo-library
21. a fleet claim or await has no overall deadline or cancellation; needs the fleet client's held signal parameters
22. live stamps collector (staleStampsV1, pruneLaneStampsV1) is a later design
23. already listed as held by the bring package of m01, m02, m06, m08, m15 (machines differ)
24. live has publishCanvasRuntimeAssetsV1
25. already listed as held by the bring package of m11 (machines differ)
26. already listed as held by the bring package of m02, m06 (machines differ)
27. live lacks it; waiting stages change the same file, e.g. m02-bring-repo-library
28. already listed as held by the bring package of m01, m02, m15 (machines differ)
29. in a waiting stage, not live yet: gaps-1026
30. already listed as held by the bring package of m02, m15 (machines differ)
31. already listed as held by the bring package of m15 (machines differ)
32. already listed as held by the bring package of m02 (machines differ)
33. in live
34. already listed as held by the bring package of m02, m11 (machines differ)
35. already listed as held by the bring package of m01, m02, m06, m15 (machines differ)
36. live lacks it; waiting stages change the same file, e.g. m17-bring-repo-library
37. already listed as held by the bring package of m01, m02, m06, m08, m17 (machines differ)
38. live lacks it; waiting stages change the same file, e.g. created-2-rivals-hold
39. already listed as held by the bring package of m06, m17 (machines differ)
40. already listed as held by the bring package of m01, m06, m08, m15, m17 (machines differ)
41. live lacks it; waiting stages change the same file, e.g. check-laws-1d
42. live has stepped draining (drainYieldingV1)
43. already listed as held by the bring package of m02, m08 (machines differ)
44. live lacks it; waiting stages change the same file, e.g. hub-keeps-more-free-r1
45. live lacks it; waiting stages change the same file, e.g. cache-wedge
46. live classifies through its own store facts and hold keys
47. live lacks it; waiting stages change the same file, e.g. registry-keeps-keys
48. separate blob timeout; without a caller passing it nothing changes
49. live lacks it; waiting stages change the same file, e.g. behind-workers-are-remembered
50. explicit input directories for offloaded actions; needs a compiler policy module that is nowhere
51. live lacks it; waiting stages change the same file, e.g. common-batch-5a5
52. offload cost per variant and preparation time; many pending stages rewrite the offload
53. live sidecar starts from a sealed snapshot with a ready fallback
54. capacity program (grant standing)
55. serve-at-once and applying lock; publication-phased and start-door stages cover parts
56. adoption of the sealed implementation only for named commands; start-door stages change the same code
57. live has the slice boot import
58. half lost: the live test also needs withoutHostRequesterV1 and requester tracking, found nowhere
59. already listed as held by the bring package of m01, m02 (machines differ)
60. capture re-checks bytes, removes emptied folders, refuses root links; needs snapshot texts loader
61. live lacks it; waiting stages change the same file, e.g. receipt-schema-both
62. already listed as held by the bring package of m08 (machines differ)
63. in a waiting stage, not live yet: m11-bring-repo-library
64. live lacks it; waiting stages change the same file, e.g. m15-bring-repo-library
65. already listed as held by the bring package of m01, m08, m11 (machines differ)
66. in a waiting stage, not live yet: m11-sent
67. graph faults with codes; needs the graph fault and degraded modules, not found
68. needs a `📤️publication` graph module that is nowhere; keeps graph publication off the main thread
69. live rewrote the admission memo writer
70. live lacks it; waiting stages change the same file, e.g. held-budget-test
71. live lacks it; waiting stages change the same file, e.g. check-b7-groups-a
72. live land has its own unverified/queued exit codes, delete and dry run
73. claim warnings at landing
74. live lacks it; waiting stages change the same file, e.g. workers-stay-awake
75. live lacks it; waiting stages change the same file, e.g. rce-last-check
76. live membership code and its stages are later
77. live lacks it; waiting stages change the same file, e.g. native-joined-COMPILE-ONLY
78. live blocker store already accepts a staged successor; blocker-segments-stage rewrites it
79. shared-worktree owners

## Looked at again before landing, 29 December, 16:55
- **Unit cache, checksum of a changing file (m08 8b768805): NOT to be landed.** Live's memo is only used when size, times and inode are those of before the reading; tried: a wrong memo with the old mark is not used. m08's text returns `null` while a file changes; the publisher records `null` as the checksum of a dependency and the look-up compares `null` with `null`: a possible wrong hit. If it is wanted: refuse to publish on `null`, treat `null` as a miss in the look-up, tests for both.
- **Snapshot lane (m08 be381a23):** proven, stage `snapshot-lane-safe-stage` (6 cases red on live, green with it; m08's test 2 red and 1 green on live, 3 green with it).
