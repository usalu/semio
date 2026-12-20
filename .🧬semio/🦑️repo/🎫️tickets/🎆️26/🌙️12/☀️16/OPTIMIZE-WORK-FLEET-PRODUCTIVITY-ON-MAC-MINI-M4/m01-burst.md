# g1-m01 burst of 2026-12-16 23:18-23:21: paths still differing from an undo-merge

Nothing here was restored. Method: for every put of g1-m01 in the burst (base set) with previous head P and m01 content E, `git merge-file current E P` (current = disk now). Rows are the paths where the merge result differs from the current file: the part of P that m01 removed and nobody re-added. `clean` = the undo-merge has no conflict (four days of edits did not touch those lines); `conflict` = hand merge needed. The user decides.

"Loads" is a heuristic from the path, not an import-graph proof: yes = non-test source, policy or schema under `framework` (read by the build or readiness at runtime); no = tests, notes, lock files.

Counts: 449 paths, 145 clean, 304 conflict, 164 with loads=yes.

## By area

| Area | Paths | Clean | Conflict | Loads yes |
| --- | --- | --- | --- | --- |
| 🛍️products/🦑️repo/🔨️modules | 197 | 80 | 117 | 110 |
| 🔨️modules/🏃️process/🏗️build | 145 | 9 | 136 | 16 |
| 🔨️modules/🏃️process/📦️artifacts | 40 | 24 | 16 | 16 |
| tickets/notes | 20 | 13 | 7 | 0 |
| 🛍️products/💻️os/🔨️modules | 18 | 6 | 12 | 12 |
| ✏️s | 13 | 3 | 10 | 0 |
| 🔨️modules/🏃️process/💾️state | 6 | 5 | 1 | 2 |
| 🔨️modules/🏃️process/🧪️testing | 3 | 1 | 2 | 1 |
| 🔨️modules/🏃️process/🧰️tools | 3 | 2 | 1 | 3 |
| 🔨️modules/🏃️process/🪪️agent-sessions | 1 | 1 | 0 | 1 |
| 🔨️modules/🌱️value/🛬️decode | 1 | 0 | 1 | 1 |
| 🔨️modules/🏃️process/🔒️leases | 1 | 1 | 0 | 1 |
| 🔨️modules/🧵️job/⏱️context | 1 | 0 | 1 | 1 |

## Paths

| Area | Path (tail) | P (before m01) | E (m01) | Current==E | Undo-merge | Loads |
| --- | --- | --- | --- | --- | --- | --- |
| 🛍️products/🦑️repo/🔨️modules | `⌨️cli/📦️packages/🦀️rust/Cargo.toml` | 5db82fe8 | c625beb0 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `⌨️cli/🧭️repo-cli/🏃️script-runtime/stage_lock.rs` | 35871f32 | 0c3ee404 | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📊️fleet/🧪️tests/🔬️unit/🦀️.rs` | 25aa65fe | 56a7d318 | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧪️tests/🔬️unit/🔗️open-ready/🦀️.rs` | b70275a5 | 304b3506 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts` | c268a114 | 419267b9 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts` | 89f294a6 | d91abad8 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/📦️budget/📂️paths/🟦️.ts` | 35b3d58a | 6c6c760b | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📥️opening/♻️reset/🔗️users/🟦️.ts` | 51291412 | f87bd30b | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📦️budget/📥️opening/♻️reset/🟦️.ts` | 01da0e60 | c898f962 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `♻️reset/🧪️tests/🔗️linked/🟦️.ts` | 31fec099 | 93c13a3f | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `📥️opening/♻️reset/🧬️schema/🔣️.json` | 9f25cfbd | 33e830c5 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📥️opening/🏪️store/🎟️reservation/🟦️.ts` | ffafe6ba | 327720a6 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📥️opening/🏪️store/🔒️custody/budget.rs` | 5e093707 | 30b85412 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📦️budget/📥️opening/🏪️store/🟦️.ts` | 14640056 | aab0f8f1 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/📦️budget/📥️opening/🟦️.ts` | 4c0bc869 | 771bb8df | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📏️headroom/🧾️closures/🏷️names/🟦️.ts` | e557dbc5 | a334c58c | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🕸️graph/📏️headroom/🧾️closures/🟦️.ts` | 234546b5 | c92db06e | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧾️closures/🧪️tests/♻️groups/busy-candidates.test.ts` | 7fa7dd9a | 9163627b | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧾️closures/🧪️tests/🛟️unknown-leaf/🟦️.ts` | 03c640ee | f23bf201 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `📏️headroom/🧾️closures/🧬️schema/🔣️.json` | cb9ab538 | f9270904 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/📦️budget/🖼️full/🟦️.ts` | 7bb5da04 | 04b8276d | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `💾️storage/🔒️enforcement/📦️budget/🟦️.ts` | 9ac81c2f | d0a977b1 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/📦️budget/🧪️tests/reader.ts` | f70d2dbc | 563d7b5c | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/📦️budget/🧪️tests/🦀️.rs` | a3e8b2bd | 98f836b6 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/📦️budget/🧬️schema/🔣️.json` | d1f464d2 | 2339e296 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔒️enforcement/🔌️nx/📦️graph/🟦️.ts` | 02a95ec8 | 62423a41 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📦️graph/🧪️tests/🏦️funded/🟦️.ts` | 8ad75cdb | ee16c6c5 | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/⚡️caching/🗂️suites/🔣️.json` | a49d1c1f | 9eab4a79 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts` | 0a9ec6f3 | 227c40f3 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📦️dependencies/🚦️concurrent/🧪️tests/🟦️.ts` | f2b40c8c | 9dd06c45 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts` | f9b1758b | 4789dcd0 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🛰️fleet-fetch/🧰️setup/🧬️schema/🔣️.json` | 005202ce | 89de6acc | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` | 236a2163 | bea04c67 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts` | 10a70f97 | 69894a3a | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🛰️fleet/🧪️tests/⚡️pipeline/🟦️.ts` | 1d5090e2 | fc470507 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗃️unit-cache/🛰️fleet/🧬️schema/🔣️.json` | 9b4d3702 | 2829c3ff | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts` | 6dfd7a63 | 9cb653b0 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧱️component/📏️minimum/🧪️tests/🟦️.test.ts` | 2f4a336d | c268fc10 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗃️unit-cache/🧵️lane/🧱️component/🟦️.ts` | 0139ee8e | b3c6bf74 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️gc/♻️auto-reclaim/🧪️tests/🟦️.ts` | 232cbba3 | 64648b79 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts` | 4cc315ff | 3afa4d34 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🗃️unit-cache/🧹️gc/🧪️tests/🟦️.ts` | 6fe6b99c | b4576019 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗃️unit-cache/🧹️gc/🧱️units/🟦️.ts` | 7abfff1b | 9336489d | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️gc/🧱️units/🧪️tests/🟦️.ts` | b29e856b | 78f89a2e | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `⚡️caching/🧪️tests/🧊️dashboard-execution/🟦️.ts` | b91b34f2 | dbb4d720 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🎛️commands/🛠️dev/📸️cut/🟦️.ts` | 23e114ff | 114371a8 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🛠️dev/📸️cut/🧪️tests/retained-control.test.ts` | fe37fb9a | 7908813f | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏃️process/🕸️wasm/🔣️policy/🟦️.ts` | 33e09e09 | caa6928d | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🗑️unit-hashes/📦️packages/🦀️rust/Cargo.toml` | 18802fa8 | 5f2893a6 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🛤️native/🗑️unit-hashes/🧪️tests/🦀️.rs` | fc720f09 | 2afc76d8 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json` | b5347df3 | f866d6d1 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `⌨️command/🦀️cargo/🛤️session/🦀️.rs` | afdf3245 | f22d669a | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🦀️cargo/🛤️session/🪝️hooks/🦀️.rs` | 8da68b29 | 83413819 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧪️tests/🧫️fixtures/📖️help/🔣️.json` | 2aad5eac | a7f8b031 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌐️remote-cache/⌨️command/🟦️.ts` | 119f2ddc | 38f0967c | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌐️remote-cache/📏️sizing/🟦️.ts` | f6de2388 | 1ed0eaa5 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌐️remote-cache/🖥️server/🟦️.ts` | 8e1251da | 673da41b | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🖥️server/🧪️tests/🚪️write-gate/🟦️.ts` | 6d07eec9 | 9211c6e0 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧪️tests/🌐️cluster/🔏️signed-fleet/🟦️.ts` | 5e155eae | 2bf1aaba | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts` | 74ea81a8 | 3a38420e | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` | 0db7bc53 | 45be9d38 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` | e08e14a7 | 45be9d38 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🚦️ready/🧪️tests/🧾️stage-completion/🟦️.ts` | 27126a15 | e5fda485 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌐️remote-execution/🛰️sidecar/🧪️tests/🟦️.ts` | 942c6d67 | 3a25033e | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌡️host-capacity/⌨️command/🟦️.ts` | f0183450 | 71d72707 | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌡️host-capacity/💽️disk/physical.rs` | f7db45e8 | 223f771d | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `💽️disk/📦️packages/🦀️rust/Cargo.toml` | e85bc6d4 | 8577f2cb | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/💽️disk/🧪️tests/admission.json` | 7e8bef93 | b34d63be | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/💽️disk/🧪️tests/admission.rs` | 015c9110 | 70ff7e00 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🏗️build/🌡️host-capacity/🟦️.ts` | e8b23a00 | 3d5a5159 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧪️tests/🌊️blocking-stdio/📜️driver.ts` | 2d1495d1 | 3108f75c | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧪️tests/🏊️farm/🟦️.ts` | 2c98b559 | 57005ebe | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧪️tests/📉️shrink/🟦️.ts` | 76cd7029 | c46edbc4 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧪️tests/🚪️root-command/🟦️.ts` | 8e10f5b3 | 35cec750 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧪️tests/🛟️unsatisfiable/🟦️.ts` | 71ad77f7 | 94736874 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts` | 1092007a | aaf3b618 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧪️tests/🪜️phases/🟦️.ts` | 5668e5fa | 824341bb | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts` | d966db49 | 58e3c4d8 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌡️host-capacity/🧹️disk-recovery/🟦️.ts` | 1898c415 | cb8df879 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️disk-recovery/🧪️tests/🌊️volume-floor/🟦️.ts` | e22c5383 | e4756dc5 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️disk-recovery/🧪️tests/🔗️run-references/🟦️.ts` | 9fd6037b | db38c42a | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts` | a518a012 | 5d16d07f | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️disk-recovery/🧪️tests/🧽️test-scratch/🟦️.ts` | b6216243 | bcef43fb | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` | 06722ff8 | 5bd501df | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts` | 7034e226 | f780d33f | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json` | 17980b42 | aeffaa02 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` | d45e2684 | 3e59a819 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️failure-backoff.test.ts` | 00197573 | 45c21577 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️host-backoff.test.ts` | 8a233fc0 | 319009d1 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️memory-deferral.test.ts` | f9734850 | 7b95e384 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🧪️tests/🟦️.ts` | 6010aa40 | 21a61cec | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🧪️tests/🧊️below-hard-stuck.test.ts` | 2376c6aa | 480856b2 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json` | 3036053b | 5e0686ee | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🎚️mode/🦀️profile/📋️constraints/🔣️.json` | b6fbd497 | e595e351 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🏃️execution/🧬️schema/🌐️remote-cache.json` | 22e1a4b3 | 7967ada5 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts` | e70d8e17 | 96f8d276 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` | 361101ef | d27b51d4 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏛️service/🌐️host/🩺️worker-state/🟨️.mjs` | 47e86290 | a63ae83b | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏡️resident/📨️protocol/🎚️policy/🟨️.d.mts` | 0a3b34bf | 1f85a739 | yes | clean | maybe |
| 🛍️products/🦑️repo/🔨️modules | `🏡️resident/🧪️tests/🩺️worker-state/🔣️.json` | d380b28e | 30ea76c6 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/📏️incremental/🏃️runner/🟦️.ts` | 16657858 | 9a8baf79 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🏗️build/📖️texts/🔣️.json` | c8c78f20 | 7efdc6e4 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/📥️inputs/💾️storage/🟨️.mjs` | c95e509d | 3d355ce2 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `💾️storage/🧪️tests/♻️scoped/🟦️.ts` | a9a9d488 | cf75496c | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `💾️storage/🧪️tests/📒️ledger/🟦️.ts` | 2d18a962 | 09b02a41 | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/📸️snapshot/🚪️door/🟦️.ts` | ccb2b882 | 795bd755 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📸️snapshot/🧪️tests/🏠️host-pressure/🏠️stages.test.ts` | 303660da | 2c739105 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `📸️snapshot/🧪️tests/🔒️lane-in-use/🟦️.ts` | 607a8e9f | 35eccbdc | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts` | c82494ec | bde4ce30 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🏗️build/🔬️test-file/🔣️.json` | 396cf767 | 8b173442 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🕸️graph/📥️load/🟦️.ts` | 9ce86bf3 | 39b5fe60 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🕸️graph/🕰️generations/📖️documents/public_catalogue.rs` | 51cea823 | c671c12c | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🗄️cas/⌨️command/🟦️.ts` | e70dcbe2 | 63a30666 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🗄️cas/🌡️partition/🟦️.ts` | b51e6db0 | 7d9b621d | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🗄️cas/🧊️volume/🧪️tests/🐍️.py` | 8141d64c | 9af06ae3 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗄️cas/🧊️volume/🧪️tests/🟦️.ts` | 28b8894b | a1cbe8b7 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧊️volume/🧪️tests/🧫️fixtures/🔣️.json` | 39aa37ff | cb07ad7a | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗄️cas/🧊️volume/🧬️schema/🔣️.json` | 02cab5af | 3b17d0c4 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🗓️scheduler/🧪️tests/🛫️single-flight/🟦️.ts` | 597e4ae4 | 67585244 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🚀️bootstrap/⌨️cli/🔌️ports/🟦️.ts` | 045c1a74 | 2f1da102 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts` | 833ce753 | 3cc7dd33 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🚀️bootstrap/⌨️cli/🧪️tests/🟦️-orig06.ts` | 49b59965 | 55157533 | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🚀️bootstrap/⌨️cli/🧪️tests/🟦️.ts` | 7f17b25c | 924fcc9c | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts` | 56df7d83 | 5383fee3 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🚉️land/🎭️stage-run/🔒️lock/command.rs` | e2c1f1de | 5b50c824 | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🚉️land/🎭️stage-run/🔒️lock/overlay.rs` | 926f3c41 | 0b5c2c42 | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🚉️land/🏠️overlay-base/🟦️.ts` | b5538338 | ee84efd7 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🚉️land/🧪️tests/🟦️.ts` | fe7199f9 | 27fc8f75 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧷️format-stamps/🧪️tests/🟦️.ts` | 0fb68e37 | aec4af6a | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧷️format-stamps/🧬️schema/🔣️.json` | 4c2a9962 | 5987ebe7 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️cache-gc/⌨️command/📸️checkout-stages/🟦️.ts` | abf461fc | adc78813 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` | 52891940 | b089debb | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` | 8a7abbaf | b089debb | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts` | c66d9f27 | 26f1a4af | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🛌️idle/📦️packages/🦀️rust/Cargo.toml` | 17277c22 | b91ae601 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/🛌️idle/🦀️.rs` | 33a751a3 | 55b617ec | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🛌️idle/🧪️tests/🚪️admission/🟦️.ts` | d1b2386c | ba038443 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🛌️idle/🧪️tests/🚪️admission/🦀️.rs` | 2c2a0fb1 | 0d70f8da | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️cache-gc/🛌️idle/🧪️tests/🟦️.ts` | 978be9a1 | ef1c42cd | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️cache-gc/🛌️idle/🧬️schema/🔣️.json` | 7f845cf3 | a5f65bba | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts` | 07302a90 | 45c364c4 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/🧪️tests/checkout-stage-pressure.json` | e6757c84 | e2d39fa0 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/🧪️tests/checkout-stage-pressure.test.ts` | 63067ba9 | b2a7bcdb | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️cache-gc/🧪️tests/🛡️charge-preview/🟦️.ts` | 6b54afe6 | 2071accf | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` | e873868b | c9821223 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/🧪️tests/🟦️.ts` | 0087fcb4 | 07d1744b | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧹️cache-gc/🪣️stage-sweep/🟦️.ts` | 102415ec | ff273099 | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts` | 9dc9d3ca | 445060a1 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧺️fleet-collect/🔌️real/🟦️.ts` | c501f096 | f3ba9a6a | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧺️fleet-collect/🧪️tests/🟦️.ts` | 76bd938e | 63c668f1 | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🧺️fleet-collect/🧬️schema/🔣️.json` | 14124405 | 40b31e69 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🩺️doctor/📖️rules/🔣️.json` | 13122001 | c6c30011 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🩺️doctor/📦️packages/🦀️rust/Cargo.toml` | a4236e5f | d86ab205 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🩺️doctor/🔌️ports/🦀️.rs` | a5d3e456 | 6848246a | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🩺️doctor/🔎️probes/🦀️.rs` | 961470a6 | 6d2d5df0 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🏗️build/🩺️doctor/🔣️policy.json` | b183858c | 18de016d | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🏗️build/🩺️doctor/🟦️.ts` | e1f19298 | 2274ad81 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🏗️build/🩺️doctor/🦀️.rs` | 5ff33102 | 807ab889 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🩺️doctor/🧪️tests/🔎️probes/🦀️.rs` | 9134c10a | 6ad68a28 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🩺️doctor/🧪️tests/🟦️.ts` | 70b8de7c | 8c4d92ce | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🩺️doctor/🧪️tests/🧫️fixtures/loader-backing.json` | 91986bbc | 79b5593a | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🩺️doctor/🧪️tests/🧫️fixtures/📄️oracle.json` | d4e2abc4 | 854535ce | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🩺️doctor/🧪️tests/🧫️fixtures/🔣️.json` | 34663f9c | 60722700 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🩺️doctor/🧬️schema/🔣️.json` | 64a8942a | f693a2a6 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🏗️build/🩺️doctor/🧮️analysis/🦀️.rs` | 4808747e | 03ed9a08 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts` | 08ca5fab | 2003d90c | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🧪️testing/🔬️slice-lab/🟦️.ts` | e1783ee9 | 1bf167a3 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🧪️testing/🔬️slice-lab/🧪️tests/🟦️.ts` | ccff6ddd | 4e62666d | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🔬️slice-lab/🧪️tests/🧊️frozen/🟦️.ts` | f4877d9c | 820d2672 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧪️testing/🔬️slice-lab/🧬️schema/🔣️.json` | a029062d | 9dbf1143 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `📚️library/🧪️testing/🧫️private-repository/🟦️.ts` | b44c7e75 | d4da82e8 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🔁️replica/🆕️newer-code/🟦️.ts` | 289818c5 | 6877ab7c | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔁️replica/📍️relocate/🧪️tests/🟦️.ts` | 5c0d8ee6 | 0e98206b | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🔁️replica/📖️texts/🔣️.json` | 95c7b4a5 | 240c8b9e | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔁️replica/🚒️edit-health/🧪️tests/🟦️.ts` | 47e98894 | 13bb260c | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🔁️replica/🥾️entry/🧪️tests/🐕️liveness.ts` | f1df7b5e | 1edd16ff | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🔁️replica/🥾️entry/🧪️tests/🚪️gate.ts` | e141856c | 83a8c981 | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts` | 884e5a27 | c6dd64d0 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts` | 884e5a27 | c6dd64d0 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🕸️mesh/🧪️tests/🧫️fixtures/🧭️reach.json` | c2237574 | 04ad0686 | no | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json` | 4b89a4b3 | 9ba4292d | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🔁️replica/🧷️sidecars/🚑️healer/🟨️.d.mts` | f60bd0a6 | d3c6ff71 | no | clean | maybe |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🗺️topology/⌨️command/🟦️.ts` | a7ba6044 | e81b0a42 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🗺️topology/🐕️watchdog/🐚️.sh` | f1af9894 | dfcdddf3 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🗺️topology/🐕️watchdog/🔣️.json` | 55ef4b49 | a8325bcf | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🗺️topology/🐕️watchdog/🟦️.ts` | 4d46b430 | 16449aa0 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🗺️topology/🐕️watchdog/🧪️tests/🔣️.json` | 1da4e610 | 8b07c8d4 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗺️topology/🐕️watchdog/🧪️tests/🟦️.ts` | 2334a8b4 | 6a239312 | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗺️topology/🐕️watchdog/🧬️schema/🔣️.json` | 4fb921b6 | 8ccc83ac | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🗺️topology/📖️texts/🔣️.json` | ac025db2 | d55a6fe3 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🗺️topology/🥾️provision/🔵️.ps1` | 8cf2d282 | e8af3854 | yes | conflict | maybe |
| 🛍️products/🦑️repo/🔨️modules | `🗺️topology/🥾️provision/🧪️tests/🟦️.ts` | ec8e835c | fb4ff7c0 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🗺️topology/🧪️tests/🔵️.ts` | d32cbc7d | 44861e5e | yes | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🗺️topology/🧪️tests/🪟️hidden-spawn/🔣️.json` | 3504dc85 | 5738b94e | yes | clean | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🩺️attest/⚖️fleet/🦀️.rs` | d002c548 | 56a5efea | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🩺️attest/🧪️tests/🟦️.ts` | 54c0ecc1 | 33cdf1b6 | no | conflict | no (test/doc) |
| 🛍️products/🦑️repo/🔨️modules | `🤝️shared-worktree/🩺️attest/🧬️schema/🔣️.json` | 937035ed | 3506866f | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🎫️gate/📋️contract/🟦️.ts` | 69db2945 | d582aa67 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🎫️gate/📖️status/🟦️.ts` | 97c81ac4 | d48c31f4 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🎫️gate/🚪️selection/🧪️tests/held.rs` | 0894147f | 84b49fcc | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🎫️gate/🚪️selection/🧪️tests/unfittable.rs` | 28fd5fea | c73ccb20 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🎫️gate/🚪️selection/🧪️tests/🦀️.rs` | 6aabc6ee | fb0a4f4e | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/📏️decision/⏳️eta/🟦️.ts` | 793f0bc6 | ad9735e6 | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs` | 4d22e5d9 | 9d7d587d | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `📏️decision/💳️charge/🧪️tests/🟦️.test.ts` | 16208707 | c8de7a5c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/📏️decision/🟦️.ts` | e67b284a | 376b4167 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/📏️decision/🦀️.rs` | ca87d66d | 3ecaa23b | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts` | 479f3715 | eb367a02 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🛤️lanes/🚪️admission/🧪️tests/🟦️.ts` | a1445610 | 9f9ae152 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/⏲️service-held/🟦️.ts` | f994a424 | 7c9f6f10 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/♻️reclaim/🟦️.ts` | 638828c7 | 7cec71f5 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/⚖️fair-admission/🟦️.ts` | c29626df | 4d94f414 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/⚖️fair-admission/🧾️wait-equation/🟦️.ts` | 6acbc319 | 8542e45c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/⚖️head-growth/🟦️.ts` | 1098ef65 | 71a0c376 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/⚖️head-growth/🦀️.rs` | 0decba7f | 100695d4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/⛓️growth-loan/🟦️.ts` | a7d0b4a7 | 6ef4be6a | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/⛓️hold-and-wait/🐍️oracle/🐍️.py` | d7c0153a | 6edfab50 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/⛓️hold-and-wait/🚪️gate/🟦️.ts` | 8f75728f | a898c3ba | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/⛓️hold-and-wait/🟦️.ts` | f62c5621 | 9f7fa944 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🌤️followup.test.ts` | 40a8c2bc | 19e77c87 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🌤️followup/🟦️.ts` | 864c14c1 | d0df7a49 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🌤️followup/🧫️fixtures/🔣️.json` | 35b79319 | b0b4090c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🌱️grow.test.ts` | ae67593d | b2e856e4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🌱️grow/🟦️.ts` | 58c4f473 | c9e2828d | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🌱️grow/🧫️fixtures/🔣️.json` | b766edc3 | c06163a0 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🌱️growth-light-lane/🟦️.test.ts` | 937716d8 | 2e7ebc86 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🌱️upgrade-grow/🟦️.ts` | 5e8258b4 | 9a8e8f0a | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🌱️upgrade-grow/🧫️fixtures/🔣️.json` | b766edc3 | c06163a0 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🎟️lane-loan/🌱️growth.test.ts` | 0fc3bd3f | 5625bd39 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🎟️lane-loan/🔒️withheld.test.ts` | cc5c6251 | 1ce591e0 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🎟️lane-loan/🟦️.ts` | b219d54b | ad38bc2c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🎟️lane-loan/🦀️.rs` | 0ecbc9dc | e461ec51 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🎢️ramp-slots/🧫️live-sample.json` | 5eff727b | dfe9410d | no | clean | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🏞️broker-spare/🟦️.ts` | 881fca2e | c6c53979 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/👥️agents.test.ts` | 3de0e8db | 86a40471 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/👥️agents/🟦️.ts` | 358283dd | ae9b7e7a | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/👥️upgrade-agents/🟦️.ts` | a722c8ab | 494200bd | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/💤️idle-cores/🟦️.ts` | d74b0bb9 | 8ba80649 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/💤️idle-grant/🟦️.ts` | 8cb9cd9a | 4b400e30 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/💳️pressure-charge/🟦️.ts` | cf5ac8f4 | cc2ebe10 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/💸️spare-arithmetic/🟦️.test.ts` | ed0dc46e | 2d99f937 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/📊️retained.json` | 1e8e1904 | d54703bd | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/📌️top-mark/🟦️.ts` | f93eaf96 | 2b322a7b | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔏️fence/🟦️.ts` | e9c40ce4 | 95d69496 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔑️exclusive-key/🟦️.ts` | 563a23c3 | c725ba1a | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🔒️rebuild-keeps-reservation.test.ts` | 67c06db2 | 4b2b7f38 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔓️loan-hold/🟦️.ts` | ca7cc5fd | e681ab7d | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔓️loan-hold/🦀️.rs` | 0026a1c4 | 17df1edc | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔨️rebuild-wait/gen.ts` | 91a7e156 | 82a0c079 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔨️rebuild-wait/🔣️.json` | 8e6d24a8 | 512c0e74 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔮️sqlite/🟦️.ts` | d115f3d6 | e8c2d42b | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🔼️upgrade.test.ts` | 32f08678 | 37d39344 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🔼️upgrade/🐍️oracle/🐍️.py` | c9ea6d0c | 8a126ff2 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🔼️upgrade/🟦️.ts` | 659522b8 | 481153f4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🔼️upgrade/🤝️mutual/🟦️.ts` | 307819dc | 39ac7e3f | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🔼️upgrade/🧫️fixtures/🔣️.json` | 5c9e66f1 | adb47d44 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🖥️service-first/🟦️.ts` | 5a2345d2 | eaa13b57 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🖥️service-rebuild/🧫️fixtures/🔣️.json` | ae580267 | 3aed2d21 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🗜️backing-model/🟦️.ts` | 6cbb1926 | 3fbaf57b | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🗜️backing-model/🦀️.rs` | 6b1aa98d | 6f1960b1 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🗿️persistent-holder/🟦️.ts` | 11bef456 | ac6baa90 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚀️offloadable/🟦️.ts` | 48e4eebf | 3cb2e302 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚏️idle-reservation/🟦️.ts` | 6fccdeb6 | cddca438 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🚦️starvation/🌊️interactive-stream/🟦️.ts` | cf4e7637 | 4f647cac | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚦️starvation/🐍️.py` | f0136dcb | 6e71c4c4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚦️starvation/🟦️.ts` | 72c83a56 | 5268376d | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🚦️starvation/🪨️unachievable-head/🐍️.py` | 7e31f31c | b1243f1f | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🚦️starvation/🪨️unachievable-head/🟦️.ts` | 49606b3d | 6e168e12 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚧️unreachable-head/🟦️.ts` | d1cc3de0 | 94b84bc3 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚧️unreachable-head/🦀️.rs` | 3762886e | 5f9c4f9c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🚪️gate.test.ts` | fa093c00 | f372b851 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚪️gate/🟦️.ts` | 1c365e6c | fbdaa4d4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚫️never-fits/🟦️.ts` | 8171388b | 3affba64 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚫️never-fits/🦀️.rs` | a693ccce | e3e1df01 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🚫️unfittable-request/🟦️.ts` | 5e14f995 | bb2af964 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🛟️capacity-starvation/🟦️.ts` | 998654a6 | 0102d469 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🛠️install-priority/🟦️.ts` | 5a08f038 | 464dba36 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🛠️install-priority/🦀️.rs` | 728324c3 | 2cee2a62 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🛤️light-lane/🟦️.ts` | a851f7ad | 79cef9ad | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🛤️light-lane/🦀️.rs` | f2262dc8 | 5018ab26 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts` | b28d9925 | 5426c58c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🤝️mutual.test.ts` | 80274cbf | 85fa4cd2 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🤫️quiet/🟦️.ts` | 992d3730 | e8d525ce | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🤲️lend/🐍️oracle/🐍️.py` | 828d2c77 | ecfafb98 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🤲️lend/🟦️.ts` | b54653ef | 61d0a9ed | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🤲️lend/🧫️fixtures/🔣️.json` | 5c2ff7d9 | f3b81877 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🥶️cold-backfill/🟦️.ts` | 277250fd | 9d9e51e1 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧊️retained-bound/🟦️.ts` | 95e712d8 | 8b1981ca | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🧗️ladder/🚪️gate/🟦️.ts` | 8abbef02 | ed1a6289 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧗️ladder/🟦️.ts` | 6aefc10b | 9a62dc9f | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧗️ladder/🦀️.rs` | c82bd12a | aaa18c0c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧫️fixtures/🔣️.json` | 582c5c04 | d2473415 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧬️rule-enum/🟦️.ts` | 6251a114 | c7e74ae3 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧮️overcommit/🟦️.ts` | 886bd8f8 | 15dfe6a2 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧯️growth-overgrant/🟦️.ts` | f220b7f0 | a32b0915 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧯️progress/🟦️.ts` | 92b4313f | 661aab56 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧱️settled-read/🟦️.ts` | 54da2565 | d765a9bb | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧳️lent-backfill/🟦️.ts` | fabd80fe | 990822d4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers.test.ts` | b464ec29 | ad8b2155 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🧾️blockers/🟦️.ts` | edd0600d | 557741ca | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🧾️blockers/🧫️fixtures/placeholder-guard.json` | 81406a5a | f3f08f31 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪁️backfill-horizon/🟦️.ts` | 9fbfeaaa | 80eab2b9 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪁️backfill-horizon/🦀️.rs` | 61505b93 | 85792678 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪂️allowance-backfill/🟦️.ts` | bdcf6eef | 479a8e37 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪂️allowance-backfill/🦀️.rs` | 2d312ee0 | 67ed8d81 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪂️backfill/🟦️.ts` | 8a16fbd9 | 75676905 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪂️easy-backfill/🟦️.ts` | a34efeb0 | 1d48f027 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪆️nested-lease/🟦️.ts` | 6699af57 | 647ceb60 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪑️foreign-accounting/🟦️.ts` | 35c50b8b | 5b89131c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪑️head-yield/🟦️.ts` | 8291a66c | 54246df1 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪓️memory-safety/🟦️.test.ts` | d52d6bea | 1f39a167 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🪜️phases/🚪️gate/🟦️.ts` | 32e2afcf | de73f351 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪟️lane-scale/🟦️.ts` | 794c0732 | 417ae4e1 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪟️lane-scale/🦀️.rs` | 1ac86212 | 5f183e03 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪢️ancestors/🟦️.ts` | abd35eba | 3339235c | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪢️in-place-growth/partial.test.ts` | 62e94f2c | abebcac4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪢️in-place-growth/🦀️partial.rs` | c67b7946 | 9a48315b | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪤️foreign-row/🟦️.ts` | 16f0d390 | 7fcb3538 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪧️wait-notice/🟦️.ts` | ef315140 | 00759b1d | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪨️unit-peak/🧫️fixtures.json` | 86de516e | 0e9e5f81 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪪️queued-since/🟦️.ts` | 8919da03 | aeb5dfb2 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪫️declared-minimum/🟦️.ts` | 18723452 | 6a906a86 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪶️graph-read-precedence/🟦️.ts` | b82bad7d | b163a2e4 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧪️tests/🪶️light-first/🟦️.ts` | d45fe288 | 74ea75d2 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🧪️tests/🪶️small-request/🧫️fixtures/🔣️.json` | b4edc5f2 | 008076c3 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🌡️host-capacity/🧬️schema/🔣️.json` | eae2c343 | 3be6122c | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🌡️host-capacity/🧲️inheritance/🧪️tests/🟦️.ts` | e0d49611 | 71110736 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏃️process/🏗️build/🏠️machine-state/🟦️.ts` | 1eac1f47 | 04850208 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🏠️machine-state/🧪️tests/🚧️bare-mount/🔣️.json` | 1c56e2b1 | 0a3c1bae | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏠️machine-state/🧪️tests/🚧️bare-mount/🟦️.ts` | f2c63da6 | bc766c21 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/🏠️machine-state/🧬️schema/🔣️.json` | 9613f4c1 | 30134675 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/💽️disk/🧪️tests/🟦️.ts` | e26f7586 | 1fa485bd | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/📈️metrics/📇️catalogue/🔣️.json` | 77aa7305 | ff273325 | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `📈️metrics/🛰️collector/🔌️host/🟦️.ts` | 552429ac | ef8e74b5 | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/📈️metrics/🛰️collector/🟦️.ts` | e16165e1 | c83b5e89 | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `📈️metrics/🛰️collector/🧪️tests/🟦️.ts` | ef353830 | 7d5fe1a6 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `📈️metrics/🛰️collector/🧬️schema/🔣️.json` | 627420f4 | 93265f73 | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/📸️checkout-snapshot/🏠️short-base/🦀️.rs` | c388c48a | 8440596e | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `📸️checkout-snapshot/🏠️short-base/🧪️tests/🟦️.ts` | ac589b61 | 94820cf0 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `📸️checkout-snapshot/🏠️short-base/🧪️tests/🦀️.rs` | 62180995 | 71d9e99d | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🏗️build | `🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts` | 55cce0f7 | 1c7905a7 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🏗️build | `🏗️build/📸️checkout-snapshot/🧪️tests/copy-cancellation.test.ts` | 84793af5 | 6802b4f7 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🎟️admission/🏔️ceiling/🧪️tests/history.json` | 29555cb2 | 2dfac482 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` | 00c56907 | 67a91e5b | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🎟️admission/🧪️tests/🧼️hermetic/🔣️.json` | e82eba04 | 2c7367b7 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `📂️mount/🧪️tests/🚧️bare-mount/🟦️.ts` | 50d3a061 | 04d6208a | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `📋️contract/📂️mount/🧪️tests/🟦️.ts` | dc97d0a2 | b8594919 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🧪️tests/🆓️unknown/🧫️fixtures/🔣️.json` | 57235cb7 | ce729453 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🌐️platform/📋️contract/🧪️tests/♻️retirement-identity.test.ts` | 5c7a8adf | f95f643e | no | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🌐️platform/📋️contract/🧪️tests/🟦️.ts` | 1f5b8584 | e9dc115d | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🥾️boot/🧪️tests/🚚️relocation/🟦️.ts` | 763a2a9e | 90450762 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🥾️boot/🩹️recovery/🧪️tests/🟦️.ts` | c66db2d0 | 535570e1 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🩹️recovery/🧪️tests/🩺️heal/🟦️.ts` | e8e486df | 01c4ea44 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🥾️boot/🩹️recovery/🩺️heal/🟦️.ts` | 70d44190 | 642a2f5f | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/🌱️birth/📦️import/🟦️.ts` | b54d1ede | b58ab3cd | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🌱️birth/📦️import/🧪️tests/🟦️.ts` | e8d732e5 | c36d2e55 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/📤️publication/🌐️platform/🟦️.ts` | 62205389 | 0927bf1e | yes | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/📤️publication/🎛️owner/🟦️.ts` | 2e7160c7 | eb01f25a | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `📤️publication/📚️witness/🧪️tests/🟦️.ts` | 02f5e063 | 425bde55 | yes | conflict | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `📤️publication/📸️observation/🧪️tests/🟦️.ts` | 1fb87d93 | 6f20c5b9 | yes | conflict | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/🔌️backends/📁️directory-partition/🟦️.ts` | f6ad15c7 | ce25a499 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🏗️native-build/💾️storage/🔌️retirement-backend/🟦️.ts` | 0e0bcce8 | c4606228 | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🏗️native-build/💾️storage/🧪️tests/🟦️.ts` | 778bf5a0 | ddc7fd11 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🏗️native-build/💾️storage/🧬️schema/🔣️.json` | 24801c27 | ef3a4b3e | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/🧱️fixed/🌱️birth/🟦️.ts` | cde23605 | 4ccf9bf1 | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🏗️native-build/💾️storage/🧱️fixed/🟦️.ts` | d55662f9 | 3cb18e4e | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/🧱️fixed/🧪️tests/🟦️.ts` | 732efea3 | 4a9bad4a | no | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/🧱️fixed/🧬️schema/🔣️.json` | e3c2bd3b | b108b2dc | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🧹️cleanup/🎛️command/🐚️shell/🟦️.ts` | a9497670 | 2ae38eb2 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🎛️command/🐚️shell/🧪️tests/🔣️.json` | 7c73bb23 | 4488c854 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🎛️command/🐚️shell/🧪️tests/🟦️.ts` | 260f28aa | 6208c7ee | no | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🧹️cleanup/🎛️command/📦️import/🟦️.ts` | ba26cc16 | 117120ab | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🧹️cleanup/📋️state/🧪️tests/🦀️.rs` | 1b34878d | 0035998f | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🧹️whole/⚖️decisions/🧪️tests/🐍️.py` | d1be01f3 | 93c2e4a7 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🏗️native-build/💾️storage/🧹️whole/🟦️.ts` | c1fb6b4b | 517048c8 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/🧹️whole/🧪️tests/🔣️.json` | b387f12e | ad2b5775 | no | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️storage/🧹️whole/🧪️tests/🟦️.ts` | 3d2dfa46 | d8c0c3d1 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `📦️artifacts/🏗️native-build/📖️texts/🔣️.json` | 320b80dc | 44a77ae0 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🏗️native-build/🧩️component-pass/🧪️tests/🦀️.rs` | 4ab9e764 | cb830767 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `💾️cache/🧹️retirement/🧪️tests/🟦️.ts` | 5a9600ec | fd3d7d04 | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/📦️artifacts | `🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts` | 1aaa3350 | de85f70a | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/📦️artifacts | `🕸️wasm-build/🧪️tests/🔁️tempfail/🟦️.ts` | e6dcf5cb | 04b22484 | yes | clean | no (test/doc) |
| tickets/notes | `🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/📓️formal-acceptance-provenance-join.md` | 40c36953 | c4de5adf | no | clean | no (test/doc) |
| tickets/notes | `🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-e2e-runbook.md` | 2e56258a | 65dfb0a8 | no | conflict | no (test/doc) |
| tickets/notes | `🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/guest-trace.test.mjs` | 92e2718a | c4d7578e | no | conflict | no (test/doc) |
| tickets/notes | `🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/inspector-browser.mjs` | 002d030c | 25fd310c | yes | clean | no (test/doc) |
| tickets/notes | `🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🐚️build-retry.sh` | 7bf2bbca | 98ddb99b | no | conflict | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/cargo-workspace-directory-reconciliation-2026-12-15.md` | f6c93b86 | 02929531 | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/check-native-contracts.py` | 346cbc5e | d9f49dd6 | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/check-play-known-source.py` | 09a430d2 | 4abf8f0c | no | conflict | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/check-play-registry.py` | 2ac17885 | 1b676e2d | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/coordinator-state.md` | 501dfd0b | a05b85f0 | no | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/framework-image-import-audit-2026-12-16.md` | 865aade3 | 112a7316 | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/graph-growth-overgrant.md` | c339d920 | 445c8eda | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/hot-volume-safety-2026-12-16.md` | a7aae7ed | 7ca18ab5 | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/local-release-verification-2026-12-15.md` | 2384b539 | d6289e4c | no | conflict | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/play-15e4-cargo-warnings.md` | 5b61b417 | 50aa3b3b | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/play-63de59e-preflight-2026-12-16.md` | 4a163453 | 88cd01da | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/progress-and-build-speed-2026-12-16.md` | 348370e0 | 2f39ebcd | no | conflict | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/snapshot-lanes-on-worktree-volume.md` | 32c5935a | be86b5d6 | yes | clean | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/toolchain-bootstrap-investigation.md` | c6d8fbb1 | c2b1e169 | yes | conflict | no (test/doc) |
| tickets/notes | `🌙️12/☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/worker-liveness-watchdog.md` | 69453752 | 583ebaf7 | yes | clean | no (test/doc) |
| 🛍️products/💻️os/🔨️modules | `💻️os/🔨️modules/🌉️mcp/README.md` | a93f1732 | 4a1e4e89 | no | clean | no (test/doc) |
| 🛍️products/💻️os/🔨️modules | `⚙️plugin-runtime/📦️packages/🦀️rust/Cargo.toml` | 582fc2b1 | eba3955b | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🦀️.rs` | 4f6f1104 | cda83366 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🧪️tests/🔬️quick/📂️folder-workspace-and-probe-documents/🦀️.rs` | fae48ac3 | b8be8b3a | no | clean | no (test/doc) |
| 🛍️products/💻️os/🔨️modules | `🔨️modules/🌉️mcp/🐚️channel/🦀️.rs` | 77ed27fb | f1be9c79 | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🏗️staging/🧪️tests/🧾️publication/🟦️.ts` | 478330c8 | 5ae68d8c | no | conflict | no (test/doc) |
| 🛍️products/💻️os/🔨️modules | `📡️stdio/🚪️gateway/🧬️schema/🔣️.json` | a0229107 | 978218fd | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `💻️os/🔨️modules/🌉️mcp/🟦️.ts` | cfb0609b | f8434298 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🎞️session/📦️packages/🦀️rust/Cargo.toml` | 4713f871 | ed9690a1 | no | clean | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🔨️modules/🌊️flow/🗃️operators/🦀️.rs` | d6888e24 | 801c2c55 | yes | clean | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🏪️store/🧵️canonical-edit/🧳️source/🦀️.rs` | 1aa6f372 | dc5175c1 | yes | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🧳️source/🧪️tests/🔬️telemetry/🦀️.rs` | d8df95b7 | 7eb0e8cf | yes | clean | no (test/doc) |
| 🛍️products/💻️os/🔨️modules | `🔗️AgentBridge/🧪️tests/🚏️artifact-routes/🟦️.ts` | 6fbaee8c | 269e17bd | no | conflict | no (test/doc) |
| 🛍️products/💻️os/🔨️modules | `🔌️plugin/⚛️reactor/💼️jobs/🦀️.rs` | 015f7cd9 | d5650149 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs` | 252d0751 | 65d78622 | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🔨️modules/🔌️plugin/🧬️schema/📜️reactor.wit` | b3a93dfe | 64881377 | no | conflict | maybe |
| 🛍️products/💻️os/🔨️modules | `🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs` | b77e77da | a421aa2c | no | conflict | yes (runtime source, policy or schema) |
| 🛍️products/💻️os/🔨️modules | `🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs` | d76e4931 | 0fd95f46 | no | conflict | yes (runtime source, policy or schema) |
| ✏️s | `✒️writer/🗿️artifacts/✒️writer/Cargo.lock` | 7cf65aa4 | 421fe22c | no | conflict | no (test/doc) |
| ✏️s | `🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock` | c0bd2ff3 | 148bd118 | no | conflict | no (test/doc) |
| ✏️s | `✏️edit/🛠️tools/🔣️fill/🦀️.rs` | e7f2cd96 | 623aced8 | no | conflict | maybe |
| ✏️s | `🚪️io/📝️text/📸️snapshot/🦀️.rs` | cd804638 | bd275818 | no | conflict | maybe |
| ✏️s | `🧬️mutations/⚙️change-solver/↩️inverse/🦀️.rs` | 0705a984 | ed028c4a | yes | clean | maybe |
| ✏️s | `🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` | fd3a8dfd | 7bda9ce6 | no | conflict | no (test/doc) |
| ✏️s | `🧬️schema/🧬️mutations/🧳️retained/🦀️.rs` | c9c36435 | 1c1b436c | yes | conflict | maybe |
| ✏️s | `💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | e614637c | 62151ba4 | no | conflict | no (test/doc) |
| ✏️s | `✏️editor/📦️packages/🦀️rust/Cargo.toml` | 46c0f5d7 | acfb3936 | no | clean | maybe |
| ✏️s | `📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock` | cfa8e060 | e8d378f7 | no | conflict | no (test/doc) |
| ✏️s | `📕️norm/🗿️artifacts/🫨️en1998/Cargo.toml` | b490c0fb | 02bf011f | no | clean | maybe |
| ✏️s | `🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock` | c0851042 | 3c4cdf5f | no | conflict | no (test/doc) |
| ✏️s | `🗄️stdio/🗿️artifacts/🧿️semio/Cargo.toml` | 95416977 | e0253f10 | no | conflict | maybe |
| 🔨️modules/🏃️process/💾️state | `🏃️process/💾️state/👁️existing/🟦️.ts` | dd05a5f9 | 80d68de0 | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/💾️state | `📤️publication/🧹️markers/🧪️tests/🟦️.ts` | 335a0a9f | 9255314e | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/💾️state | `🤝️handoff/📤️stage/🧪️tests/🟦️.ts` | 1527a21f | a05fe279 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/💾️state | `💾️state/🤝️handoff/📥️source/🟦️.ts` | 091599a9 | 1456d9c1 | yes | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/💾️state | `🏃️process/💾️state/🧪️tests/🔬️parent-envelope.test.ts` | 679bc125 | 2c9bccf7 | no | clean | no (test/doc) |
| 🔨️modules/🏃️process/💾️state | `🏃️process/💾️state/🧪️tests/🔬️remount.test.ts` | 51ac5092 | 04457385 | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/🧪️testing | `🎚️budget/🧪️tests/⏳️literal-deadlines/🔣️.json` | 54a076c5 | 795ee1fe | no | conflict | no (test/doc) |
| 🔨️modules/🏃️process/🧪️testing | `🧪️testing/🏖️sandbox/♻️reclaim/🦀️.rs` | 609863fd | eed7ae8f | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🧪️testing | `🔌️port-extraction/🧪️tests/📉️ceiling/🔣️.json` | 2b487804 | 3973ba2a | yes | clean | no (test/doc) |
| 🔨️modules/🏃️process/🧰️tools | `🏃️process/🧰️tools/🔎️resolve/🟦️.ts` | 0734c0b4 | e77f98b6 | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🧰️tools | `🔨️modules/🏃️process/🧰️tools/🔣️.json` | ce3294e1 | b5dcda36 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🧰️tools | `🏃️process/🧰️tools/🗜️runtime/🔣️.json` | 2f1c4420 | e000d45b | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🪪️agent-sessions | `🪪️agent-sessions/📦️packages/🦀️rust/Cargo.toml` | 50b19176 | b75e776e | yes | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🌱️value/🛬️decode | `🏭️construction/📦️effect/🧳️frame/🦀️.rs` | b345d851 | 2e7f5299 | no | conflict | yes (runtime source, policy or schema) |
| 🔨️modules/🏃️process/🔒️leases | `🏃️process/🔒️leases/🧭️order/🔣️policy.json` | 8a84f3c0 | dd291d57 | no | clean | yes (runtime source, policy or schema) |
| 🔨️modules/🧵️job/⏱️context | `🧵️job/⏱️context/🛬️owned/🦀️.rs` | dc175c28 | eec693bb | no | conflict | yes (runtime source, policy or schema) |
