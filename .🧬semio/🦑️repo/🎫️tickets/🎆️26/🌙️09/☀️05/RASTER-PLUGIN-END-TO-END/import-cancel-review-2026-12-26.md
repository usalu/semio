# Import cancellation review, 2026-12-26

`NaturalSourceGuest::cancel` could return Accepted on the control turn without setting `terminal_receipt_sent`. `prepare_file_action` clears the old source only when `settled()`, so a new prepare could encounter the old source after the caller was told cancellation had completed. The cancellation now records the terminal receipt before returning Accepted, returning Pending if the receipt cannot yet be paid. Existing JSON-driven staging cases now assert settlement and prepare a second source. This is a concrete defect; it is not established that it explains the 6195 observation that no transfer band appeared.

The progress control previously presented mutable `operation.generation`, which changes during artifact publication; a queued Cancel can therefore fail equality after that change. Mounted operations already retain the immutable `admission_generation`, used by commit-witness routing as their original identity. Progress now presents it and cancellation checks it exactly with operation ID, actor and instance. A pending latest-wins command can rebase before mounting, so it now captures the original admission generation and passes it to the mounted owner; both pending and mounted routes present and check that value. The integration law simulates a changed current generation, asserts the displayed identity remains the admission generation, rejects another generation and accepts the original. Published operations retain the existing finished-result behavior. Operation IDs are minted process-unique by `allocate_operation_id_in_slot`.

`repo test-file` for `natural-source-test.rs` timed out at the MCP 300-second deadline without a verdict. The dry-run passed and routes to `semio-plugin-decl-media --lib`, with a 900-second test budget. Blocker `g1-m18-973` records the timeout. No browser acceptance was run. The modified law was not confirmed red or green.

The test-host helper is not independently routed by `repo test-file`; its caller is `plugin-runtime-plugin-builder-contract-part-3/🦀️.rs`. That MCP call also timed out at 300 seconds. Direct exact test runs were cancelled while waiting for capacity at the coordinator’s request; neither began compilation. Each required 2112 MB. Blocker `g1-m18-982` records the capacity limitation. Rerun:

```sh
repo test-rust semio_plugin_tests_16::plugin_builder_contract_tests_3::a_settled_a_replaced_and_a_cancelled_typed_operation_all_release_their_exact_slot
repo test-rust semio_plugin_decl_media::original_media::natural_source::tests::cancel_during_staging_reaches_the_terminal_receipt
```
