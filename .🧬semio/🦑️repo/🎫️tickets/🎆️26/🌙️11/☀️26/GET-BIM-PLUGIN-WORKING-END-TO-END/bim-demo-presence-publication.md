# Demo House retained-source publication failure

The React playground served the staged component WASM receipt `2d27cf38624c9557d53d2fffcecfd951d41e5e1b13c0200c26f34c58cf4125d5`. Demo House opened with three canvases. Immediately after turn 217 published, the guest panicked in `RetainedCloneSourceAdmission::drop` with `original source admission retains unpaid custody`.

A worker console hook captured the WASM stack at the panic. Matching normalized full bodies of equal length against archives from the same component build identified the following active path.

| Core function | Rust symbol |
|---|---|
| 48156 | `RetainedCloneSourceAdmission<BimPresenceDiff, …>::drop` |
| 42040 | `MutationApplyEdit<BimPresence, BimPresenceMutation>::advance_impl` |
| 41591 | `PagedSemanticEdit<BimPresence, BimPresenceMutation, …>` |
| 41589, 41607 | `NativeSemanticPreparation<BimPresence, …>` |
| 44294 | `ArtifactReplayPreparationTask<BimPresence, BimPresenceMutation>::step` |
| 44290, 44288 | `ArtifactDerivedOperation<BimPresence, BimPresenceMutation>::step_task` and `step` |
| 44441 | Plugin transient publication's `Preparation<BimPresence, …>` |

The source stage called `take_output` into a temporary `Option`. The first paid invocation creates a resident destination marker and yields `Progress`; its admission still holds the owner and lease. The mutation treated the populated option as complete and dropped the admission. The cancellation route used the same temporary option and early drop. Both paths need the same destination across turns and must wait for the admission's terminal state before removing it.

The WGPU media roster independently uses the same temporary-output pattern in its measurement and close paths. Its close sequence also visits the destination ahead of the admission. The two fixes are being implemented and tested separately.

[Initial panic capture and ownership candidates](bim-demo-admission-panic.md)
