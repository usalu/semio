# BIM source custody and staging checkpoint

## Exact candidate

The latest isolated candidate is `zar-inline-bytes`, with 91 paths and inventory SHA-256 `7db100f43c89a77ff7b2bc8f832083e1c4c59183522434a7c7b7ae5e583e285f`. Composition was run `20261212T081438040Z-39235-4r0r0j`, live preimage and capacity-interface checks were `20261212T081446340Z-39384-qxi8fn`, and the two final Rust sources parsed with rustfmt in `20261212T081446348Z-39385-2y2pqf`. No shared source was promoted.

The original IFC writer start owns the actual empty Part21 builder under an admitted original-job source loan. It validates operation, generation and parent, then returns the loan through controlled retirement after cancellation. Warm IFC startup uses the same empty constructor. It still needs the actual authored snapshot binding, source-funded graph bootstrap and command integration. The staged regression covers refusal, wrong operation and cancellation. The exact writer parsed in `20261212T081241406Z-37030-pdrd6e`. See [the writer receipt](ifc-original-empty-writer-zao.md).

The IFC2X3 frontier now reborrows the original graph through a fixed-capacity Part21 value path and tracks immutable string scans with a concrete byte cursor. These two changes introduce no additional owned traversal allocation and keep IFC-specific decisions inside the provider. The byte cursor has a passing language-neutral UTF-8 test. The Rust regressions remain uncompiled. The boxed provider still needs an honest admitted lifetime before command mounting. Its size quote cannot account for or retire the allocation by itself. A concrete inline frontier is in progress. See [the path receipt](ifc2x3-inline-path.md) and [the byte-cursor receipt](ifc2x3-inline-bytes.md).

## Staging tool regression

The existing BIM candidate composer retained all verified source buffers at once, wrote fresh independent copies and left its private pending directory when composition failed after copying started. The new implementation uses one 64 KiB buffer for hashing, asks the filesystem for independent copy-on-write copies with ordinary copy fallback, verifies the final copied bytes and removes its private partial tree on failure. The filesystem may use ordinary copies. Actual physical block savings have not been measured. The local filesystem here is macOS. Other platforms have not been exercised.

The [composition regression](bim-stage-composition.test.ts) reproduced a leaked pending tree in `20261212T081037505Z-34452-0sh9f0` and passed in `20261212T081119784Z-35321-t682fl`. It also checks attested bytes, independent mutation and bad-digest refusal. The updated tool reproduced the previously verified 91-path candidate with exactly the same inventory digest in `20261212T081119784Z-35320-qfc42i`. The guarded checker verified the duplicate before it was removed. The original candidate remains available.

## macOS capacity and outstanding acceptance

The 08:09 UTC capacity sample had warning pressure, 2,862 MiB available, about −2,421 MiB effective headroom and 11,753 MiB swap. The fleet still had zero ready workers. Three live MCP servers were direct children of the same Codex process. The broker saw about 150 MiB resident per service tree and the collector was actively reclaiming. No evidence showed an abandoned service suitable for termination. None was signalled. Guarded light checks ran when admitted and no new full build was started. The original cuts remained under their read-only lease. The historical Claude Code pause is a separate incident with evidence of a recursive Cargo/UI-contract build tree. Its previously implemented recursion refusal and Warden containment are recorded in [the incident report](codex-fleet-memory-incident.md). Cross-platform containment remains incompletely verified.

The full hosted browser, fresh same-cut IFC–BCF GUID check, registered Stdio worker and native WGPU House acceptance still need an admitted current build. Cold House must have its complete source-funded graph and final publication. There is no verified end-to-end pass or reliable finish time.
