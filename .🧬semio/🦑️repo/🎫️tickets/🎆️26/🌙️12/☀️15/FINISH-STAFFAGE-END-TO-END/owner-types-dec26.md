# Staffage owner TypeScript follow-up, 26 December

The full owner program still fails: run 20261226T152632788Z-24081-7a60sf, exit 2, with 69 diagnostic lines. None are in Staffage site files. Two concern the process test worker learning contract; 67 concern imported repo infrastructure. Examples include erasable syntax, missing graph and source revision exports, and mismatched cache, remote execution, and shared-worktree contracts. Reported as blocker g1-m03-406.

The narrower site program passes: run 20261226T152632788Z-24080-kcgzk0, exit 0.

Process corrections in this follow-up:
- Guard the disappearing disk reservation file before passing its timestamp to the liveness check.
- Treat unavailable Darwin footprint values as absent and retain the existing RSS fallback.
- Use the admitted done report for peak-hint fields.
- Widen the component batch reduction accumulator to its intended boolean measurement type.

Files changed:
- 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/📈️overhead/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts

Focused Bun run 20261226T152624353Z-23938-7gm63w passed 7 tests and 42 assertions across planner/broker keys, warm batch credits, and outlier peaks; the first two suites compare with independent Python models. An initial runner invocation omitted the required ./ path prefix and was rejected before running tests.

## Continued repair

The full owner check now passes: run 20261226T154243098Z-51492-6paivb, exit 0. This supersedes the earlier failing count above.

The repairs align process learning, scheduler authority, source-revision and graph declaration contracts with actual runtime fields. Graph loading now calls the existing persisted-half and fleet publication implementations directly; it formerly looked up absent exports from the inference module and silently skipped these paths. Captured source validation reads bytes from the closure's content map by digest. Other changes narrow optional values, restore declared snapshot policy fields, use validated compiler partition and green predicate identifiers, and replace non-erasable constructor parameter properties with explicit fields.

Validation through repo tools exec --light bun -- test:
- Graph persistence and fleet publication: run 20261226T153024316Z-30663-7vk49i, 26 tests and 126 assertions passed, including independent Python oracle comparisons.
- Green generation, dependency standing, short places, resident capacity and retained Cargo checks: run 20261226T154339018Z-53058-78cdf9, 36 tests and 282 assertions passed, including independent models.
- Owner checkpoints and root rebasing: run 20261226T154403262Z-53868-cvfk6h, 27 tests and 135 assertions passed, including an independent oracle.
- Process readiness and remote worker execution: run 20261226T154500740Z-55505-wb66eu, 27 tests and 303 assertions passed.

All framework files changed in this follow-up:
- 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/💽️disk-reservations/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/📈️overhead/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📐️learning/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🛬️adoption/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧹️maintenance/🔍️eligibility/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗓️scheduler/📣️demand/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🩻️cause/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🌳️state/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️downloads/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️test-rust/📸️retained/👷️worker/🎛️terminal.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🗄️store/🔒️ownership/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🛡️replay/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📣️conflicts/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🗃️lost-layout/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧩️change-set/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/🟨️.d.mts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🔌️load/🟨️.d.mts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🧷️standing/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/📦️sdk/📥️source/🧳️supply/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🎛️runtime/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🩹️snapshot-refresh/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🕳️blind-journal/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🎯️exact/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/⚓️funded.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🔗️attach/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/📡️session/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/📸️source.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🛰️plan/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🏠️short-places/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts
