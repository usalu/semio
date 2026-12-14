# Document Original Selector Retirement

Native 0008 failed with E0277 because the Layout display-list retirement derive contains `Option<DocumentOriginalImageSelector>` and the selector did not implement `RetireOwned`. Its two owned strings now use the framework fieldwise retirement derive in `🧰️framework/🔨️modules/🎠️kernel/📦️document-original/🦀️.rs`, retaining paid, bounded retirement of both allocations.

The regression in `🧰️framework/🔨️modules/🎠️kernel/♻️retirement/🧪️tests/🦀️.rs` reads the existing language-neutral selector fixture and reuses the established controlled retirement harness, checking zero progress or heap activity for starved and insufficient grants, per-step accounting, and full release. It is registered in `semio-framework` as test target `original_kernel_retirement`.

Coordinated verification command (not yet run): `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework --test original_kernel_retirement document_original_selector_retires_both_owned_fields_with_paid_work`. No Cargo build was started by this task; the Native compile and regression remain unverified until the coordinator runs the managed lane.

The test ran from the exact framework manifest and passed in 20261213T023802602Z-45866-y0uxbr. The grant-sensitive test constructs the real native image selector and exercises both owned strings under the same retained-work retirement harness used by the kernel. One test passed. The larger mounted Drawing suite earlier in the same shell did not run because its support crate's memory growth request expired. The selector result is independent of that suite and of the pending Native runtime mount.

## Shared selector JSON contract, 03:42 UTC

Native 0011 reached the Layout component and reported a second E0277 at the canvas layer boundary. The original selector implemented paid retirement, but serde could not encode it for the renderer. The shared kernel selector now serializes both fields under the existing `linkId` and `hash` contract. The independent language-neutral selector row now checks exact JSON output before the paid retirement assertion.

Both held cuts contained the same missing trait and the same canvas call. Signed 0059 was cancelled after that source comparison, with the established descriptor and compiler-cache evidence retained. Fresh Native 0012 and signed React 0060 commands are active. The exact selector test and the direct Layout engine check were started to validate the correction ahead of component staging.
