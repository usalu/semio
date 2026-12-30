# Guest source limit lookahead

`repo limits --json ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts` is the supported scoped, non-compiling lookahead and was already running under the coordinator; this audit did not duplicate it. `🏗️build/🚧️limits/🦀️crates/🟦️.ts::limitsMeasureCrateV1` reads the compiler admission source closure (`readRustSourceClosureV1`) and sums per-file `activeLines`. Cargo early admission uses the same crate reader and `limitsAdmitCratesV1`, with the same boundary refusal keys. Thus this is the same active-line metric as Cargo admission.

The read-only limits scan takes the largest closure across its entries and host, wasm and browser cfg sets, including tests; Cargo admission filters entry kinds by selected verb and flags. Compiler-generated references remain pending dep-info qualification. Consequently a reported maximum can exceed a particular guest compile, and a passing scan is not proof of the final generated closure or a compiled result. Scope covers only manifests selected beneath the named folder. No build was started by this audit.

## Retained guest plan investigation

The producer receipt `20261229T145006428Z-59363-e2y1oo` records parent invocation and terminal failure, not its complete Cargo unit graph. Its retained output reports sampled source-admission progress and the 1,673-unit total, but does not enumerate the remaining unit identities, cfg sets, roles or source roots. The last observed near-limit warning before failure is `semio-s-artifact-stdio-dxf-snapshot`, 3,707/4,000 active lines at unit 1005; it had already been admitted and is not evidence of a remaining failure. Unit 1028 failed on glTF at 4,007/4,000. No later offender is identified in that receipt.

The existing limits API shares the admission counter, but the available receipt does not provide the exact remaining production-unit selection needed to run it with matching Cargo target and cfg. The already-running folder limits scan is a conservative lookahead, not an exact reconstruction of that plan. No additional scan, cache write, compilation, or product edit was performed.
