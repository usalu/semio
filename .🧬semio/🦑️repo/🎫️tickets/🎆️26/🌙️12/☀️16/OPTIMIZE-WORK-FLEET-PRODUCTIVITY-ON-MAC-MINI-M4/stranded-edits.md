# Stranded edits from paused workers

Method: start version = newest journal put before the file mtime; live file compared with it; merges done on temporary copies (`git merge-file`, JSON-aware for the help catalogue). Each batch was followed by the four entry-point imports (sidecar agent, sidecar health, cache-gc command, replica) which all load; batches were 5 files per 15 s from 17:57, earlier ones were larger.

## Counts

| origin | verdict | files |
|---|---|---|
| g1-m03 | clash | 49 |
| g1-m03 | in-place | 5 |
| g1-m03 | landed | 84 |
| g1-m03 | landed-merged | 3 |
| g1-m03 | pending-new | 40 |
| g1-m03 | pending-write | 38 |
| g1-m03 | pending-write-nobase | 1 |
| g1-m03 | superseded | 12 |
| g1-m10 | pending-differs | 8 |
| g1-m10 | pending-new | 6 |
| g1-m10 | pending-write | 17 |
| g1-m17 | pending-differs | 8 |
| g1-m17 | pending-new | 1 |
| g1-m17 | pending-write | 12 |
| g1-m17 | skip-generated | 1 |
| g1-m21 | pending-differs | 16 |
| g1-m21 | pending-new | 3 |
| g1-m21 | pending-write | 11 |

## Written by this run for other owners (exact paths and shas)

- limits TS twin: `🚧️limits/🦀️crates/🟦️.ts` bd1e6a7e, `⌨️command/🧪️tests/🟦️.ts` b62c2991; surface `📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts` now re-exports type CargoSourceUnitIdentityV1 (hand edit, not from a harvest).
- help catalogue `⚙️operations/📖️help/🗜️runtime/🔣️.json`: hand merge, only `--charges` added (global flag, capacity operation flags, status subcommand synopsis); sha 0db9499a. m03 `--subtree` was not added.
- mcp: build-surface asset/fixture/rs three-way merged (remote-cache status row untouched); flag-contract.test.ts passes (3/3).

## Merges the user should check (unsure)

- help runtime json (`--charges` only; live catalogue lacks `--summary`, so the synopsis reads `[--json [--charges]] [--pressure-history]`).
- Clean textual merges of: why-not-ready (ts, json, cases.json, rs), worker-status activation ts, mcp build-surface trio. Passing tests were run only where listed in the table.
- Units schema took the harvested version (only drops a `required` list; test source-boundary passes).

## Superseded and undone (live code has a newer design)

Scheduler capture/miss tests and capture ts (m03 08:23, m10 11:09, m17 10:52, m21 10:51 all older than live a93c24 at 17:42), plan authored test and plan schema, diagnostics release-progress units test, source-admission-clock test. Cross-origin same-path edits (capture ts and its tests, machine .mjs/.d.mts, store-receipt, storage ts, sparse ts, release json) are not landed; machine .mjs/.d.mts of m10/m21 differ.

## Not harvested here / notes

- m03 `🎫️gate/📜️receipt/🦀️.rs` is not in the harvest (live 2519dfc0 untouched).
- m13 also has a harvest list; not processed.
- m17 `__pycache__` pyc skipped. m21 `🏛️sealed` files and admission Cargo.toml not landed (half finished, owner decision).
- Failing tests not caused by this run: test-file suite table check lists stale-sample/unavailable.test.ts and release-units.test.ts as lacking a feature case.

## Table

| origin | sha | verdict | action | check | path |
|---|---|---|---|---|---|
| g1-m03 | f5aa7a56 | clash | kept live file (340c52c0), harvested not written | nobase | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests/🔣️.json` |
| g1-m03 | 7f282a95 | clash | kept live file (7ee2a1f9), harvested not written | nobase | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests/🦀️.rs` |
| g1-m03 | 10bc8dc4 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests/🟦️.test.ts` |
| g1-m03 | 03f1a2e3 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery/🧪️tests/delivery.tsv` |
| g1-m03 | fbc34f61 | clash | kept live file (f46408df), harvested not written | nobase | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery/🧪️tests/🦀️.rs` |
| g1-m03 | e43e121e | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/arguments.rs` |
| g1-m03 | d3e91820 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🦀️.rs` |
| g1-m03 | ce0c9826 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🦀️.rs` |
| g1-m03 | 187a7f5a | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🧬️schema/🔣️.json` |
| g1-m03 | 29ee26c4 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📂️roster/🦀️.rs` |
| g1-m03 | 5692735c | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🦀️.rs` |
| g1-m03 | ed92eaef | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📜️entry/delivery-fixture.rs` |
| g1-m03 | 154ed1b4 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts` |
| g1-m03 | 1bb189ad | landed-merged | merged and written (live sha 4c7c8fb1) | merge verified by tests of batch | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🖼️assets/🏗️build-surface.json` |
| g1-m03 | 6b2a579a | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🧪️tests/arguments.json` |
| g1-m03 | 21caa2e8 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️charge-report/🔣️.json` |
| g1-m03 | 336fa8eb | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/💳️charge-report/🦀️.rs` |
| g1-m03 | 56603f5a | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛤️light-lane/🦀️.rs` |
| g1-m03 | ae9c8cb6 | clash | kept live file (0db9499a), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json` |
| g1-m03 | 1f0f5761 | in-place | live equals harvested (landed by others or earlier) | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/📋️status/🧪️tests/🟦️.ts` |
| g1-m03 | 1cb75401 | clash | kept live file (3f7615ef), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🎫️queue/🦀️.rs` |
| g1-m03 | 46714dca | clash | kept live file (444a5ce4), harvested not written | conflict2 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs` |
| g1-m03 | 9448d3bb | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📜️entry/delivery.test.ts` |
| g1-m03 | f247566c | superseded | landed, tests failed against newer live design; undone | undone-restored | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/🟦️.ts` |
| g1-m03 | f216ec77 | pending-write | prepared, not landed (install scope freeze) | e5b67766 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔐️compiler-delivery/🟦️.ts` |
| g1-m03 | 75664af5 | clash | kept live file (026c1ed6), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests/mcp-identity-admission.json` |
| g1-m03 | 1efc991c | clash | kept live file (95a59ead), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-identity-timeout.ts` |
| g1-m03 | 11096336 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/📥️source.ts` |
| g1-m03 | 197d32f6 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts` |
| g1-m03 | ef675bd3 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/👷️worker.ts` |
| g1-m03 | d98904ff | clash | kept live file (b4aa872b), harvested not written | conflict2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🧪️tests/mcp-identity-admission.test.ts` |
| g1-m03 | a16255aa | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/🧪️tests/🟦️.test.ts` |
| g1-m03 | 05a8cdef | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/🧪️tests/worker.json` |
| g1-m03 | 1425245e | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/🧪️tests/worker.test.ts` |
| g1-m03 | 88a530f0 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧒️child/🦀️.rs` |
| g1-m03 | 30b2b161 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs` |
| g1-m03 | 9f30deb8 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs` |
| g1-m03 | 2c957ce4 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🌱️growth/🛤️port/🦀️.rs` |
| g1-m03 | 6143e003 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🔌️growth.rs` |
| g1-m03 | fd159701 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🔌️worker.rs` |
| g1-m03 | 33731c44 | landed-merged | merged and written (live sha 07a9e3f4) | merge verified by tests of batch | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json` |
| g1-m03 | ecf23570 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🏗️build-surface/📜️policy/🦀️.rs` |
| g1-m03 | 4526f060 | landed-merged | merged and written (live sha 6386fad9) | merge verified by tests of batch | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🏗️build-surface/🦀️.rs` |
| g1-m03 | 8d07c3e5 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧷️invocation/🦀️.rs` |
| g1-m03 | d59d7474 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🏗️build-surface/🟦️.ts` |
| g1-m03 | c6ab60c1 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🌱️supplement.rs` |
| g1-m03 | 0805af69 | clash | kept live file (81efa899), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs` |
| g1-m03 | c4008568 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🚦️arguments/🦀️.rs` |
| g1-m03 | b4282f10 | pending-write | prepared, not landed (install scope freeze) | f2a7b9a2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🔖️version/🦀️.rs` |
| g1-m03 | a3d05651 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🧪️tests/logs-journal.test.ts` |
| g1-m03 | 79056a51 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🟦️.ts` |
| g1-m03 | 0492e5da | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/🧪️tests/generated-closure.json` |
| g1-m03 | 99cd1b84 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🧪️tests/🚧️source-boundary/🔣️.json` |
| g1-m03 | bc4e87b0 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🧪️tests/🚧️source-boundary/🟦️.test.ts` |
| g1-m03 | ba266445 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🦀️.rs` |
| g1-m03 | 3e1649c5 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🚧️boundary/🦀️.rs` |
| g1-m03 | a9b65e49 | in-place | live equals harvested (landed by others or earlier) | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🧬️schema/🔣️.json` |
| g1-m03 | 22ef4415 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts` |
| g1-m03 | bae0209f | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🔣️.json` |
| g1-m03 | b157a89b | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/ownership.json` |
| g1-m03 | c51a1bbf | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🟦️.ts` |
| g1-m03 | 5756d7f9 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/🟦️.test.ts` |
| g1-m03 | 3555b98f | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/📋️report/🦀️.rs` |
| g1-m03 | 471ead56 | in-place | live equals harvested (landed by others or earlier) | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🦀️.rs` |
| g1-m03 | 6bc49e45 | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/⏱️source-admission-clock/🔣️.json` |
| g1-m03 | 4dee7673 | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/⏱️source-admission-clock/🟦️.test.ts` |
| g1-m03 | c796db6d | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/🧪️tests/unit-ceilings.json` |
| g1-m03 | b62c2991 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/🧪️tests/🟦️.ts` |
| g1-m03 | bd1e6a7e | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts` |
| g1-m03 | 5b54ed21 | superseded | landed, tests failed against newer live design; undone | undone-restored | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧬️schema/🔣️.json` |
| g1-m03 | 0c59f574 | clash | kept live file (d09b368a), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🟦️.ts` |
| g1-m03 | b2cb5215 | pending-write | prepared, not landed (install scope freeze) | b50cefa8 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🟨️status.mjs` |
| g1-m03 | 8c40515a | clash | kept live file (4d6dd952), harvested not written | conflict3 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/📥️capture/🟦️.ts` |
| g1-m03 | aee7e81f | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧪️tests/🔎️authored/🔣️.json` |
| g1-m03 | dad3fcae | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📋️plan/🧪️tests/🔎️authored/🟦️.test.ts` |
| g1-m03 | 447d4ed8 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/compiler-birth.tsv` |
| g1-m03 | b404af3c | pending-write | prepared, not landed (install scope freeze) | 4026bfe4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/🟦️.ts` |
| g1-m03 | 0141c3ff | clash | kept live file (7763b491), harvested not written | nobase | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/retained-reader.json` |
| g1-m03 | 9cf38fe3 | clash | kept live file (7cc713be), harvested not written | nobase | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/retained-reader.test.ts` |
| g1-m03 | b57b3b5f | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/plan-handoff.json` |
| g1-m03 | 65432091 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/plan-handoff.test.ts` |
| g1-m03 | 1857f484 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/authored-progress.json` |
| g1-m03 | 924fb9d5 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts` |
| g1-m03 | e06fb16a | clash | kept live file (a93c2405), harvested not written | nobase | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` |
| g1-m03 | 186ef7b1 | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/🔣️capture.json` |
| g1-m03 | d575f2b8 | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/capture.test.ts` |
| g1-m03 | 0a2c136e | clash | kept live file (f4903714), harvested not written | nobase | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧬️schema/🔣️.json` |
| g1-m03 | af92c076 | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/miss.json` |
| g1-m03 | afc26b86 | pending-write | prepared, not landed (install scope freeze) | 30512207 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts` |
| g1-m03 | cb7b0c1a | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🧪️tests/miss.test.ts` |
| g1-m03 | c721e8a8 | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🧪️tests/📈️release-progress/units.json` |
| g1-m03 | b2e8491f | superseded | landed, tests failed against newer live design; undone | undone-removed | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🧪️tests/📈️release-progress/units.test.ts` |
| g1-m03 | 2299cd17 | clash | kept live file (42c38186), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📣️diagnostics/🟦️.ts` |
| g1-m03 | dc6b0792 | clash | kept live file (a88811e9), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏗️artifact/🟦️.ts` |
| g1-m03 | 306ff97f | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🧬️schema/🔣️.json` |
| g1-m03 | c6775d12 | clash | kept live file (4ceee8c3), harvested not written | conflict2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` |
| g1-m03 | 769b7fde | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🧪️tests/🔣️.json` |
| g1-m03 | cbfbab43 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🧪️tests/🟦️.test.ts` |
| g1-m03 | b714ef8f | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/release-preflight.test.ts` |
| g1-m03 | bde2fd62 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📊️backing/🟦️.ts` |
| g1-m03 | fa7bba83 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪟️native-memory/🧪️tests/🧫️fixtures/birth.json` |
| g1-m03 | 59aec60c | in-place | live equals harvested (landed by others or earlier) | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts` |
| g1-m03 | cf05434b | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪟️native-memory/🧬️schema/🔣️.json` |
| g1-m03 | 99c0cb60 | pending-write | prepared, not landed (install scope freeze) | eb9b7fc9 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/exact-rust-authority.test.ts` |
| g1-m03 | f88bccf6 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪟️native-memory/🧪️tests/🟦️.ts` |
| g1-m03 | 7810f320 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/windows-ownership.json` |
| g1-m03 | a8ce2ed6 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪟️windows/🟦️.ts` |
| g1-m03 | 50ab6155 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔬️footprint/🟦️.ts` |
| g1-m03 | 7b16e3f6 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪟️native-memory/🟦️.ts` |
| g1-m03 | 61f751ea | pending-write | prepared, not landed (install scope freeze) | e400f931 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/artifacts.json` |
| g1-m03 | 0a0d5d23 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-download.json` |
| g1-m03 | 49516724 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-download.test.ts` |
| g1-m03 | 4f96e371 | pending-write | prepared, not landed (install scope freeze) | 2478e892 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/artifacts.test.ts` |
| g1-m03 | 73e46b71 | pending-write | prepared, not landed (install scope freeze) | 22dd4d9a | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📦️artifacts/🟦️.ts` |
| g1-m03 | 40c535dc | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📦️artifacts/📤️publication/🟦️.ts` |
| g1-m03 | ecffcd22 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-upload.json` |
| g1-m03 | af891b04 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/stream-upload.test.ts` |
| g1-m03 | 66ded311 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🧪️tests/public-handoff.json` |
| g1-m03 | 570a2931 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🚪️worker/🦀️.rs` |
| g1-m03 | 482ec31b | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/🟦️.ts` |
| g1-m03 | 835661ca | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🟦️.ts` |
| g1-m03 | b9625ee4 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🟦️.ts` |
| g1-m03 | 6a2e066e | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🐹️go/🧪️tests/public-handoff.test.ts` |
| g1-m03 | 402bf727 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⚙️compiler/🧪️tests/result.json` |
| g1-m03 | 4c88af35 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⚙️compiler/🧪️tests/result.test.ts` |
| g1-m03 | 8cbf9f1f | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⚙️compiler/🔣️.json` |
| g1-m03 | 9ba3f956 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⚙️compiler/result.rs` |
| g1-m03 | 27ca81af | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⚙️compiler/🦀️.rs` |
| g1-m03 | a50b58c8 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/⚙️compiler/🟦️.ts` |
| g1-m03 | 94946711 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/settlement.test.ts` |
| g1-m03 | 99b5f638 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/settlement.json` |
| g1-m03 | fad5435a | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🔣️.json` |
| g1-m03 | 43af1036 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs` |
| g1-m03 | f1e6d6cd | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🧪️tests.rs` |
| g1-m03 | 4cb9193b | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/native.ts` |
| g1-m03 | 9cec9b13 | landed | written by this run | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/cargo-phases.test.ts` |
| g1-m03 | c3051bd3 | clash | kept live file (c4b513a4), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🦀️.rs` |
| g1-m03 | 76093b44 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🧪️tests/identity.json` |
| g1-m03 | a7cf412f | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-receive.json` |
| g1-m03 | 5e10d964 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔌️keep-alive/📥️response-limit/🟦️.ts` |
| g1-m03 | d4acedf0 | clash | kept live file (8789fba9), harvested not written | nobase | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/identity.rs` |
| g1-m03 | f82f7fbb | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/identity_macos.rs` |
| g1-m03 | 132b209e | clash | kept live file (82b56f63), harvested not written | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🟦️.ts` |
| g1-m03 | a1b5eeb3 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🎟️lease/stop-transfer.json` |
| g1-m03 | b6071440 | pending-write | prepared, not landed (install scope freeze) | 5de66e34 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️agent/🎟️lease/🟦️.ts` |
| g1-m03 | 56dd67ff | clash | kept live file (a3097108), harvested not written | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🔣️.json` |
| g1-m03 | 54789fc0 | clash | kept live file (32fcdfd4), harvested not written | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️cases.json` |
| g1-m03 | 53876744 | pending-write | prepared, not landed (install scope freeze) | 42640806 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🟦️.ts` |
| g1-m03 | 4b351d91 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/🎟️lease/stop-transfer.test.ts` |
| g1-m03 | 7cf8d433 | pending-write-nobase | prepared, not landed (install scope freeze) | b8474727 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests/cache.json` |
| g1-m03 | e45edf7f | clash | kept live file (6b9b4b69), harvested not written | conflict2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` |
| g1-m03 | 764f28f4 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-upload.json` |
| g1-m03 | 278b88b7 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-upload.test.ts` |
| g1-m03 | 460fbd50 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔌️keep-alive/📤️request-extent/🟦️.ts` |
| g1-m03 | 70fbbdee | pending-write | prepared, not landed (install scope freeze) | ec147725 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts` |
| g1-m03 | 26a068cc | pending-write | prepared, not landed (install scope freeze) | 7d423954 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚧️consent-blocked/identity-collection.json` |
| g1-m03 | d93e8239 | clash | kept live file (ce204beb), harvested not written | conflict4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts` |
| g1-m03 | e5878659 | clash | kept live file (14e2e694), harvested not written | conflict2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts` |
| g1-m03 | c28dc06c | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🧪️tests/prepare-child.json` |
| g1-m03 | cd46cbf6 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🧪️tests/prepare-child.test.ts` |
| g1-m03 | faa5f2cd | pending-write | prepared, not landed (install scope freeze) | 576fa1e2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚀️start/🔣️.json` |
| g1-m03 | 3f3bc59c | pending-write | prepared, not landed (install scope freeze) | 75aea390 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🩺️status-native/🦀️.rs` |
| g1-m03 | a1f56d0a | pending-write | prepared, not landed (install scope freeze) | d4545943 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🪟️windows/🔌️abi/🦀️.rs` |
| g1-m03 | 25f2c183 | clash | kept live file (8777a157), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/🔣️.json` |
| g1-m03 | c5680ceb | clash | kept live file (195b38df), harvested not written | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧬️schema/🔣️.json` |
| g1-m03 | db09ea00 | clash | kept live file (4528d303), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🟦️.ts` |
| g1-m03 | 1c0b344d | clash | kept live file (c41dd14b), harvested not written | conflict2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/🟦️.test.ts` |
| g1-m03 | 522e6932 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚀️start/🦀️.rs` |
| g1-m03 | 71ef39f4 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚀️start/warm-route.json` |
| g1-m03 | b4c7f4eb | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🚀️start/windows.rs` |
| g1-m03 | 3e67fda7 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🚀️start/🦀️.rs` |
| g1-m03 | e867b334 | clash | kept live file (850ee539), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts` |
| g1-m03 | 7bbb4956 | pending-write | prepared, not landed (install scope freeze) | 4a432371 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.test.ts` |
| g1-m03 | f132058c | pending-write | prepared, not landed (install scope freeze) | 1e180310 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.json` |
| g1-m03 | 9f997f17 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🪪️retained/🧪️tests/retained-inputs.json` |
| g1-m03 | b1e5f01c | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/production-preflight.json` |
| g1-m03 | 515ef037 | clash | kept live file (c1ae9660), harvested not written | conflict3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔣️.json` |
| g1-m03 | f428d48a | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/authored-progress.test.ts` |
| g1-m03 | e2ee329b | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/production-preflight.test.ts` |
| g1-m03 | ddf77778 | pending-write | prepared, not landed (install scope freeze) | d4f7f459 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/📣️demand/🟦️.ts` |
| g1-m03 | a774a589 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/📣️demand-policy/🔣️.json` |
| g1-m03 | 3c4ea62a | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🧪️tests/demand-report.json` |
| g1-m03 | 064ae2cf | pending-write | prepared, not landed (install scope freeze) | 16933d86 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🧪️tests/🟦️.ts` |
| g1-m03 | bb05bacf | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🧪️tests/📣️demand-policy/🟦️.ts` |
| g1-m03 | 7d658723 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🖥️server/🧪️tests/demand-authorization.json` |
| g1-m03 | 641c62be | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🖥️server/🧪️tests/demand-authorization.test.ts` |
| g1-m03 | 05d4e0f3 | pending-write | prepared, not landed (install scope freeze) | bb96a475 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🧬️schema/🔣️.json` |
| g1-m03 | 162f8309 | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🤝️release/🧪️tests/🔣️.json` |
| g1-m03 | 77ad51bb | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🤝️release/🧪️tests/🦀️.rs` |
| g1-m03 | 1ec625cf | pending-new | prepared, not landed (install scope freeze) | absent | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🤝️release/🧪️tests/🐍️oracle.py` |
| g1-m03 | 3415a042 | clash | kept live file (9ee359ec), harvested not written | conflict4 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts` |
| g1-m03 | be4a47ee | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📖️texts/🔣️.json` |
| g1-m03 | 99c93596 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🦀️compiler/🧪️tests/boundary.json` |
| g1-m03 | 33e87540 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🦀️compiler/🧪️tests/🟦️.ts` |
| g1-m03 | a31ecbe9 | pending-write | prepared, not landed (install scope freeze) | ea1b0bb8 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🔣️warden.tsv` |
| g1-m03 | e964a142 | pending-write | prepared, not landed (install scope freeze) | a88bdf40 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🧪️tests/🔣️stall.json` |
| g1-m03 | 3ffcf162 | pending-write | prepared, not landed (install scope freeze) | 5239323f | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🧬️schema/🔣️.json` |
| g1-m03 | 7296da65 | pending-write | prepared, not landed (install scope freeze) | 02f9886d | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/📸️checkpoint/🦀️.rs` |
| g1-m03 | c5df9e13 | pending-write | prepared, not landed (install scope freeze) | 197abb0f | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🧪️tests/🦀️.rs` |
| g1-m03 | 29515d22 | pending-write | prepared, not landed (install scope freeze) | 54717639 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/📥️load/🦀️.rs` |
| g1-m03 | a87e0f85 | pending-write | prepared, not landed (install scope freeze) | d57b54e7 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🧪️tests/🦀️.rs` |
| g1-m03 | dc87ba88 | pending-write | prepared, not landed (install scope freeze) | e2b58687 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💽️engine-persist/🦀️.rs` |
| g1-m03 | afc83596 | pending-write | prepared, not landed (install scope freeze) | 1e1c08eb | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-catalog-stage.ts` |
| g1-m03 | 46ab0957 | pending-write | prepared, not landed (install scope freeze) | 5e6d9650 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/💔️silence/🟦️.ts` |
| g1-m03 | 39e13cfa | in-place | live equals harvested (landed by others or earlier) | live sha equals harvest | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🏃️run/🟦️.ts` |
| g1-m03 | ec789b43 | clash | kept live file (ceb0cc2d), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts` |
| g1-m03 | fb03da89 | clash | kept live file (ffa3e753), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts` |
| g1-m03 | 05eb3667 | clash | kept live file (7d29d687), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧺️unmanaged/🟦️.ts` |
| g1-m03 | f2ff2135 | clash | kept live file (5ffbcef4), harvested not written | conflict3 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🟦️.ts` |
| g1-m03 | e7b39b4c | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧪️tests/scoped.json` |
| g1-m03 | 0105b776 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧬️schema/🔣️.json` |
| g1-m03 | 32732454 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧪️tests/scoped-oracle.py` |
| g1-m03 | fc761d59 | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🧪️tests/🟦️.ts` |
| g1-m03 | 3f71685f | landed | written by this run | live sha equals harvest | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/pressure_history.rs` |
| g1-m03 | f652c83e | pending-write | prepared, not landed (install scope freeze) | 37956f11 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🧪️tests/🦀️.rs` |
| g1-m03 | c3f46c0d | clash | kept live file (b5c90bdb), harvested not written | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🦀️.rs` |
| g1-m03 | 054bf9a0 | pending-write | prepared, not landed (install scope freeze) | f277ef95 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs` |
| g1-m03 | 91d606b3 | pending-write | prepared, not landed (install scope freeze) | ff389bab | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔐️sealed/🟦️.ts` |
| g1-m03 | d208ec7a | clash | kept live file (ae4f05c2), harvested not written | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` |
| g1-m03 | 3762fa2b | pending-write | prepared, not landed (install scope freeze) | ef4e4f8d | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts` |
| g1-m03 | 73274b08 | clash | kept live file (441f0298), harvested not written | conflict7 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧬️schema/🔣️.json` |
| g1-m03 | faae159d | clash | kept live file (aa354ba4), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧪️tests/child.ts` |
| g1-m03 | bf86a482 | clash | kept live file (1d2ba52e), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🤝️handover/🧪️tests/🟦️.test.ts` |
| g1-m03 | b264ff9d | clash | kept live file (766ebd5a), harvested not written | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` |
| g1-m03 | a873cbc8 | clash | kept live file (030fd026), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧬️schema/🔣️.json` |
| g1-m03 | e502d0be | clash | kept live file (88b27d80), harvested not written | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/retained_test.rs` |
| g1-m03 | e365ecaf | clash | kept live file (12468352), harvested not written | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🚦️activation/🟦️.ts` |
| g1-m03 | ac34f6ae | clash | kept live file (8c31662c), harvested not written | conflict2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml` |
| g1-m03 | d966e68e | clash | kept live file (8ce6f5cf), harvested not written | conflict4 | `🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts` |
| g1-m03 | 4a7c4716 | pending-write | prepared, not landed (install scope freeze) | 8c7506ad | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts` |
| g1-m03 | 25dc7f59 | pending-write | prepared, not landed (install scope freeze) | 2ac7580f | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts` |
| g1-m03 | a50d5904 | pending-write | prepared, not landed (install scope freeze) | b8d9b201 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` |
| g1-m10 | 82ea6afe | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🧪️tests/playground-capacity.json` |
| g1-m10 | 04a665f6 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts` |
| g1-m10 | 8db88c9e | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎛️commands/🌱️birth/🟦️.ts` |
| g1-m10 | dea86b04 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🧪️tests/🟦️.test.ts` |
| g1-m10 | 232cf1e7 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` |
| g1-m10 | c180c9dd | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🔣️.json` |
| g1-m10 | f1ef11d1 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🟦️.ts` |
| g1-m10 | e059aa96 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔒️leases/⌨️command/📦️packages/🦀️rust/Cargo.toml` |
| g1-m10 | 9ca8d4ba | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🪪️session/🦀️.rs` |
| g1-m10 | d5047f83 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/📦️packages/🦀️rust/Cargo.toml` |
| g1-m10 | 5f8e8c5f | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🩹️repair/🟨️.mjs` |
| g1-m10 | 440841f5 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🩹️repair/🟨️.d.mts` |
| g1-m10 | 774e609c | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🧯️dependency-heal/🧪️tests/🟦️.ts` |
| g1-m10 | b0d29615 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/🔣️.json` |
| g1-m10 | 3eb03f9f | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/fleet-reader.test.ts` |
| g1-m10 | 71c83d60 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔣️.json` |
| g1-m10 | 6f9e97ed | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests/cache.test.ts` |
| g1-m10 | e20faac9 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🧬️schema/🔣️.json` |
| g1-m10 | cc508c16 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` |
| g1-m10 | 59125407 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.d.mts` |
| g1-m10 | 019e1487 | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🧪️tests/fingerprint.test.ts` |
| g1-m10 | 7971ed00 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs` |
| g1-m10 | cd1c084a | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/compiler-case.test.ts` |
| g1-m10 | 53ffdfc5 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/compiler-case.json` |
| g1-m10 | a91c3234 | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/retained-plan-inspect.json` |
| g1-m10 | 5671a73f | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🧪️tests/retained-plan-inspect.test.ts` |
| g1-m10 | 1ef091c5 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/funded-retirement.test.ts` |
| g1-m10 | 8a69ebf7 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/release-units.json` |
| g1-m10 | 30bea59b | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/📈️progress/release-units.test.ts` |
| g1-m10 | 51a5c39e | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/settled.json` |
| g1-m10 | da94dc75 | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/settled.test.ts` |
| g1-m17 | 7335fa26 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/🌲️subtree/🦀️.rs` |
| g1-m17 | c05b3692 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🤝️layout-browser/📤️launch.ts` |
| g1-m17 | d7d899a0 | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔐️compiler-delivery/🧪️tests/🟦️.test.ts` |
| g1-m17 | dfb7f865 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔐️compiler-delivery/🟦️.ts` |
| g1-m17 | 3a5ba909 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts` |
| g1-m17 | ad387801 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🟦️.test.ts` |
| g1-m17 | 9059fcad | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` |
| g1-m17 | 3eb18903 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts` |
| g1-m17 | d4b7aa09 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🐍️.py` |
| g1-m17 | e61fe363 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-parser.json` |
| g1-m17 | f0568e8d | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json` |
| g1-m17 | 60aa2bf4 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts` |
| g1-m17 | 3cf579ba | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🧯️daemons/🧪️tests/🧫️fixtures/🔣️.json` |
| g1-m17 | d311e0f2 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🧯️daemons/🧪️tests/🐍️oracle/🐍️.py` |
| g1-m17 | 37946bf4 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🚪️entry-sites/entry-owners.json` |
| g1-m17 | a6a88600 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🚪️entry-sites/🟦️.ts` |
| g1-m17 | 655ce428 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts` |
| g1-m17 | f1ed91dd | skip-generated | not landed (generated file) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧪️tests/🤝️compatibility/__pycache__/🐍️.cpython-314.pyc` |
| g1-m17 | 05aa18e9 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🦀️.rs` |
| g1-m17 | 2ea46f53 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs` |
| g1-m17 | 21575cee | pending-differs | prepared, not landed (install scope freeze) | conflict3 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts` |
| g1-m17 | 7e8699e4 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.d.mts` |
| g1-m21 | a4dedf24 | pending-differs | prepared, not landed (install scope freeze) | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🧪️tests/placement-budget.test.ts` |
| g1-m21 | 4b502cf9 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🧪️tests/placement-budget.json` |
| g1-m21 | f5097023 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️texts/🔣️.json` |
| g1-m21 | 949f75c9 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🔣️.json` |
| g1-m21 | a7232738 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🧪️tests/🟦️.test.ts` |
| g1-m21 | f6d5d75d | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/📥️capture/🟦️.ts` |
| g1-m21 | 5b4ba918 | pending-differs | prepared, not landed (install scope freeze) | nobase | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.lock` |
| g1-m21 | 5cdcf508 | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/📨️delivery/🧪️tests/🔣️.tsv` |
| g1-m21 | 353a8f08 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️.ts` |
| g1-m21 | 3d46d959 | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/📨️delivery/🦀️.rs` |
| g1-m21 | 6b3fcba3 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.d.mts` |
| g1-m21 | ba48ea24 | pending-differs | prepared, not landed (install scope freeze) | conflict3 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/☁️fleet-content/🟦️.ts` |
| g1-m21 | 3656cf8e | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs` |
| g1-m21 | 624ea581 | pending-differs | prepared, not landed (install scope freeze) | nobase | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🧪️tests/🧫️fixtures/rust.json` |
| g1-m21 | 2dad7dcb | pending-differs | prepared, not landed (install scope freeze) | nobase | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🧪️tests/🔣️.json` |
| g1-m21 | 63dd6af0 | pending-differs | prepared, not landed (install scope freeze) | conflict1 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/☁️fleet-content/🧪️tests/🟦️.ts` |
| g1-m21 | 8c06a90d | pending-differs | prepared, not landed (install scope freeze) | nobase | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🟦️.ts` |
| g1-m21 | 6d154b1e | pending-differs | prepared, not landed (install scope freeze) | nobase | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🔎️receipt/🧪️tests/🟦️.test.ts` |
| g1-m21 | 1f81cb80 | pending-differs | prepared, not landed (install scope freeze) | conflict2 | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧾️json-reach/🟦️.ts` |
| g1-m21 | 24d80493 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/🟦️.ts` |
| g1-m21 | 611f0d09 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs` |
| g1-m21 | c56f9c05 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🧪️tests/🟦️.ts` |
| g1-m21 | 3f7eeba1 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.d.mts` |
| g1-m21 | 21e3f497 | pending-new | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/✅️verified-capture/exact-capture.json` |
| g1-m21 | 163da81e | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts` |
| g1-m21 | e222f6e3 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/✅️verified-capture/🟦️.ts` |
| g1-m21 | ed42c67c | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts` |
| g1-m21 | eba835d7 | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/exact-source.json` |
| g1-m21 | e9454b0f | pending-write | prepared, not landed (install scope freeze) | - | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/exact-source.test.ts` |
| g1-m21 | 0933806b | pending-differs | prepared, not landed (install scope freeze) | clean | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/📦️packages/🦀️rust/Cargo.toml` |
