# Capacity sampler drift, 10:54 UTC

The current `💥️broken/🛰️shard/🟦️.ts:12` lazily requires `hostAvailableOrFreeBytesV1` and calls it as a guaranteed number. The live `🌡️host-capacity/📡️sampling/🟦️.ts:225` exports `hostAvailableBytesV1`, returning `number | undefined`, and does not export the old symbol. Thus the stale consumer fails when `brokenSelfV1` samples; the cast does not create an export. This inspection found that concrete consumer, not a complete repository-wide enumeration.

The clean owner fix is to use the current typed sampler and make missing availability fail closed in shard eligibility, with platform and unavailable-source tests; do not restore the retired API or substitute an unverified memory value. Earlier [recovered source evidence](bim-recovered-source-1438.md) records six matching consumer repairs and [light lane evidence](light-lane-exact-admission-1709.md) records their prior focused tests; verify current preimages and obtain source-owner coordination before applying anything in the fenced shared tree.

[Prior sealed-route evidence](bcf-markup-lifecycle-boundary.md) establishes inline sealed repo commands succeeded while a stdin script invoked the live launcher and failed the removed import. It does not establish that an arbitrary currently installed sealed capacity command is safe or its source identity. Use the existing authenticated sealed inline entry only after its current receipt and exact route are verified; no status workaround was launched or proven in this audit. No source, service or fleet state was changed.


## Current recheck

Live sampler SHA-256 `002fbf53e1a41d4b0d34057c1a28d0ab8fe7dc049d46544575f2f9cec1b41230` still exposes `hostAvailableBytesV1(): number | undefined`; the static metrics collector import of the removed export blocks linking. Four stale live consumer preimages match the existing staged scripts: metrics collector host `42b1b3e064eed37de900c0a88ea8fc6f749fdd378127741f3f3ea4152a0763d6`; broken shard `070fb5da41ceea623c47f796eb2fb7d187610c41270d96b0e55d12df37593196`; graph owner pool `364dfd5ec3370f47a072ea9e72dd20bc6e6ba83b9b459729d49ad1d9aa0e8ffe`; walk farm `fe923dec4711b11973d94d7fa68d8e81f9ae662ae20a1f6b1bb6ef3e9f6db390`.

Existing unpublished normalized stages are `host-sampling-consumer-recovery` SHA-256 `a3041e2268eb2c94abd2a680d5933150c22850a3a2f20e0da62d1bcab51e082b` and `host-sampling-build-recovery` SHA-256 `6a0d70b7a7af5c1bed1d727ffb6f608629f2b7849228e6de49f3086b7b3d53ba`. Their proposed consumer changes retain unknown observations and fail closed for eligibility. Revalidate every stage preimage before use; matching four stale consumers alone does not establish full stage applicability. Read-only run `20261213T000424132Z-57634-sk7wwj`; no current runtime proof or live modification.


## Unknown-observation contract recheck

At 00:56 the collector host, collector interface and test, shard and continuous test still match the previously staged five preimage hashes. The sampler returns number or undefined. Collector should expose total but omit freeBytes when unknown; its pick helper omits the available metric. Shard should omit freeMegabytes and availableMegabytes; its local row remains not-ready and not-idle, while brokenJobsV1(undefined) conservatively returns one. The existing private stage adds focused unknown observation cases.

One additional cross-platform test correction is necessary: collector test line 425 unconditionally compares sources.memory().freeBytes with total. Once freeBytes is optional, assert that comparison only when defined and separately test the unavailable case. The five-file patch alone does not repair other stale graph consumers or clear the coordinator-retired origin. No live edits or build were made.


## Optional-memory test successor

Private object-backed host-sampling-optional-test-delta updates manifest SHA-256 5aa953116f626568955d60384223ba480f8d85bf2d4df9869294cc326b528efb guards the existing staged collector test preimage 22cfa701c2c0788fa058ba80b2878b9beef8e96818b6d4e0eb7fedc2ba955b11 and changes the real-host comparison to run only when freeBytes is defined; postimage 5c5459f2720aaa28a09b0b8d3039133bfa8fc290f0b11301cbdd4ec4afc28d22 parses as TypeScript.

Managed run 20261213T020721481Z-62194-zu9z1v passed verify-current-capacity-sampler-consumers.ts against pinned host-sampling-build-recovery. It exercises injected undefined, zero and measured host samples, unknown peer/self refusal and brokenJobsV1(undefined) == 0. Correction: the live old shard returns one on undefined, as described above; the later private build-recovery successor intentionally changes this to zero. This is a source-overlay test with a sampler stub, not a live capacity observation or toolchain deployment. No live source or service changed.
