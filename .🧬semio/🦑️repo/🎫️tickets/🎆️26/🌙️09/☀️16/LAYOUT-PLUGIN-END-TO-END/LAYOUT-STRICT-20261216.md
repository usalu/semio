# Layout Strict Verification

The earlier `layout:typescript:strict` run failed in shared process code on an auxiliary input union and an activity resource union. `🎛️owned-execution/🟦️.ts` now narrows the `{text}|{bytes}` union and publishes the selected value unchanged. The existing auxiliary suite passed 13 tests, including actual text and binary pipe publication with independent SHA-256 checks (`repo test-file`, snapshot `51de3dfeb801`). Remote-only execution had no idle worker; the successful run used the local fallback.

A fleet `repo typecheck` of `🌎️hub/🧩️compositions/📏️layout` with all errors requested did not complete after more than 100 seconds and was cancelled. No current strict pass is established by this investigation.

A local targeted `repo typecheck` of the two previously failing process files also did not complete after more than 90 seconds and was cancelled. The current progress schema includes `nx:authorizers-source` in both the regular and counted label maps, unlike the earlier error; its current compilation remains unverified.

React descriptor compilation exposed stale `NativeRetirementDecodeControl` imports after its owner moved to the retirement crate. Job context step and its receiving test now use that crate directly, already declared in the corresponding manifest. Descriptor verification is pending the coordinator's retry.

The same stale import in replication retained typed-root was also switched to its existing direct retirement dependency. The running native check may use a snapshot predating this fix.

The declared strict run later identified three host capacity type errors. The gate passed an unused floor field to the ancestor override, and the memory safety policy type omitted two grant-margin fields already present at runtime. Removed the unused argument and included both fields in the policy type. Targeted `repo test-file` passed 25 tests across the driver-last and ancestor suites on snapshot `d742dd323c4c`, including the independent grant boundary oracle. A strict compiler rerun is pending.

The coordinator subsequently confirmed Layout strict passes. A Wasm compile then exposed missing app dependencies on the existing tool-records and original-read crates, and job-contract imports for their records and completion fault. Restored those dependencies, their Cargo.lock edges, and direct type imports. Other missing ownership provider modules are being handled separately; the next Wasm build must verify the combined integration.

A later Wasm compile reached plugin-job and found stale imports of the natural source contract, bounded tool fault, and time-travel predicate. Updated reserved job and other plugin consumers of the same moved symbols to use tool-records and viewer-actions directly; the public plugin app facade explicitly reexports the fault and predicate for clients. The affected manifests already declare the owning crates. A further Wasm build is needed to verify compilation.

The next Wasm build passed reserved job but exposed five more stale imports. Reactor app and retained-command now use the records and viewer-actions owners directly. A static scan also corrected adjacent imports in reactor plugin-exchange, instance command-routes, and instance plugin-app implementation. Those crates already declare their direct dependencies. Compilation is pending the coordinator's next build; the separate retained-operation field restoration remains with its owner.

Wasm run `w1DH7ZL` found the reactor trait had lost segmented download retirement and the commit-witness arguments. Restored the trait and concrete forwarding, including the existing media retirement transfer, and recovered the command route's witness guards and propagation from the `1797294545822-000000-g1-m14` lost copy. Direct actions without a witness and a non-witness test explicitly pass false. No compiler was launched; the coordinator's next build must verify this restoration.

Wasm cut `a9a1da70f1b2` found missing matcher metadata ownership. Restored the matcher field as `(NativeSchemaKeyMetadata, drive::Settlement)`, initialized it empty, and recovered the pre-overwrite close guard and terminal check. Selection resumes that exact stored operation while its Post or Release remains unsettled; this avoids losing custody after the underlying frame changes. The existing metadata interruption and close tests require a subsequent build; no heavy test was launched concurrently.

Matcher files: `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs` and `🧭walk.rs` in the same folder. The guard, initialization, terminal check and selection intent were recovered from `.cache/f/lost/1797385154056-000000-g1-m14` and `1797385154360-000000-g1-m14`; the field uses the current driver's own `drive::Settlement` to avoid the prior cross-owner mismatch. A lightweight live-source assertion checked the field, initialization, guard, terminal check, selection and both settlement variants. It is not a Rust compilation or behavioral test; the existing interruption and close fixtures remain to be run.

Wasm run `wHxlYKf` exposed that `plugin-exchange` compiles in `semio-plugin-runtime-exchange`, not the root plugin crate. Added its direct viewer-actions dependency and synchronized the root, hub and Layout artifact lock edges. A lightweight source check confirmed all three lock blocks contain the edge. Compilation is pending.

The coordinator reran the exact declared strict TypeScript options and all three entry files using the repository-pinned Bun and TypeScript. It exited 0 with no diagnostics after the capacity and Windows pointer changes. See [the verification report](CODEX-LAYOUT-END-TO-END-20261216.md).
