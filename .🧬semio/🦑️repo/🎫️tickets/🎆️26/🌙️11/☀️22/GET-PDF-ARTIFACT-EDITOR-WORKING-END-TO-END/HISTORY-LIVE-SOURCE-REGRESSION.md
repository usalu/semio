# Live Source fallback regression draft

`history-source-live.draft.rs` is a new ticket-only native test module, intended for the existing `job/context/🧪️tests/📊️native-progress` harness. It reuses that harness’s real `OriginalJobFixtureCaller`, admitted decoder, Source dispatch, `measured/account` receipt checks, `quantum`, and paid `close`. It creates a stable test-owned destination, claims actual Source credit on the same origin through `with_original_source_effect`, and posts the real claim metadata and Work. The credit is returned using the same budget’s settlement and acknowledgement, with the original claim still in its stable destination.

The test explicitly checks all three necessary conditions before fallback: the Source’s total remaining stock covers the 4 KiB batch and scope headroom; currently free stock is below that batch threshold due to the other live claim; and currently free stock still covers the one-action quote plus scope headroom. It checks the optional preflight leaves free stock unchanged, takes the exact one-action Source scope, and observes exactly one paid action. After the other owner’s claim is returned and acknowledged, it requires the preflight to select the bounded batch, exercises eight paid actions through the actual adaptive exact Source scope and original Work effect, checks the same Source dispatch identity, and closes the decoder and caller.

This covers the genuine Source admission/fallback seam and receipt custody. Its eight actions are a small test producer, not the Pack parser or `RetainedPersistedDocumentHydration::step_native_mutation`; therefore a separate hydration actor regression is still required to prove the production caller chooses that branch and preserves a real mutation frontier. The existing `raw_pack_value_` tests exercise the opt-in Pack cursor separately. Neither layer is a substitute for the combined actor or browser gate.

`prepare-history-live-source.ts --check` verifies one exact mount anchor in the existing native-progress test root, that the destination does not exist, and all target paths are within 256 characters. `--apply` additionally requires the Source preflight method to be present; it has not been run while the release sources are frozen. The draft passed a Rust AST parse only. It has not been type-checked, mounted, or executed. In particular, the exact locally acknowledged claim teardown and the free-stock interval must be confirmed by the focused native run before treating the test as evidence.

After coordinated staging and after applying `prepare-history-preflight.ts --apply`, mount with `prepare-history-live-source.ts --apply`. The workspace manifest is `🧵️job/⏱️context/📦️packages/🦀️rust/Cargo.toml`, which already declares `[[test]] name = "original-native-progress"` under feature `testkit` and the required caller and return-budget dependencies. A focused broker invocation is:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-framework-job-context --features testkit --test original-native-progress original_source_free_credit_selects_fallback_then_paid_batch
```

No Cargo lane, tracked-source edit, or browser run was started for this draft.

The regression is now mounted in `history-source-free.rs` and referenced by the native-progress test. It remains unexecuted. In the shared checkout use the owner's `🧰️framework/Cargo.toml` workspace manifest with the integration test target and `testkit` feature from the command above. This selects the package as a workspace member and enables its development dependencies.
