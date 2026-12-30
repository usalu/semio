# Restored replay compile-readiness scan

Bounded static source review only; no build or product edits. No additional obvious non-test compile stopper was found in the five restored production files after the known OriginalWireSourceIdentity and atomic inbox fixes. This is not a Rust type check or evidence that the full dependency closure compiles.

Reviewed local source SHA-256:

- backbone/replay-large-source.rs: 73e6addb9ddf67f3f50117a7260fd9c6b618e40c27794f1f6cba559768640ab3
- backbone/replay-ordinary.rs: 8a44a7dce923a6a93847df7b02ca365ffcc108d5000371f4b4597eccf67a97e7
- backbone/replay-source.rs: 3e9360998767210deb4bd6e9dd3855715fc32793228a6051942882f057c04267
- engine/derived-replay/replay-probe/🦀️.rs: d90932f152f9431940dcd5194ac69820798ed53ef019c67a5bbd8a9926362634
- engine/derived-replay/replay-probe/factory/🦀️.rs: 1277d1d91b369faddac67b65048ee4d32091dcaddbed601af8c71b593768bd20

The backbone root mounts all three replay modules; the derived-replay root mounts replay-probe, which mounts its factory. The source and large-source use the shared crate-visible NEXT_ISSUANCE and ReplayFrameInput; SPR exports the causal alias, source trait, limits, payload and envelope used by these modules. Probe super imports exist in derived-replay; the direct StoreLog search, read-key and duplicate-readiness methods and original history projection are present with corresponding visible signatures. RetainedCausalBatchReceiver and its demand API are present in replication. The scan did not check all trait bounds, generated dependency manifests, test-only code, behavioral correctness, or any unrelated module.
