# Native store and reactor test readiness

The launcher install on snapshot 58cc73c8a9bf failed before publication in native retirement (E0433, excessive leading super); owner is repairing it. No new test request or install was started. Wait for the owner's explicit successful installed-launcher signal. Its source, contract, short machine state and tool registry must be accepted by the normal repo ingress; existing producer fingerprints must remain current, otherwise their legitimate generators run. The normal resource gate and disk admission apply. Prior one-job runs asked for about 2.1 GiB and could grow to around 4 GiB; host disk free is not a memory admission guarantee.

Use the already installed short-state dependency generation and tools; no redundant installer. With the owner's authenticated short NODE_PATH and SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/sbim, use CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 and the following repo Cargo arguments:

`repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --jobs 1 --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍓️tests-08/📦️packages/🦀️rust/Cargo.toml' -p semio-plugin-tests-08 --lib checked_out_initializer_failure_retains_receipt_and_drains_without_another_callback -- --nocapture`

This exact test contains both receipt-present and receipt-consumed fixture rows, checks unfunded preservation, funded handoff and terminal drain. It has not yet run: retry 3 failed at unresolved retirement-control imports, retry 4 failed at jsdom producer before Rust.

For the independent bounded close discriminator test, use the same flags and change manifest/package to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍈️tests-10/📦️packages/🦀️rust/Cargo.toml`, `semio-plugin-tests-10`, and test filter `close_worker_reason_is_bounded_and_allowlisted`. That crate mounts part-2, which includes the dispatch tests. The eight case language-neutral fixture includes the terminal literal and a private suffix withheld. The earlier reactor native run exited 130 in capacity wait. These targeted filters still compile their full library-test dependency graphs.

The store test and cleanup vocabulary are byte-identical to retained c8a62457 at inspection; the live matcher differs from c8 but retains its metadata field. This comparison does not establish semantic or compiled equivalence. Prior successful matcher regression is documented in codex-bim-verification.md.
