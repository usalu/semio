# Native Progress Test Repair

Funded Cargo run `20261220T053218296Z-99227-o80vys` compiled production Job but reported three test-side stale accesses. The source child is currently exported by `semio-framework-job-context-step`, so the test uses that owner with an explicit Job dev-dependency; the accepted proof comes through the already linked native-owned decoding reexport. The old removed headroom query is replaced by the live stock invariant: a second scope admission is refused while the held scope serial and held item count stay unchanged. The typed observation and child proof assertions remain intact.

Both changed Rust files parse without errors (`20261220T073608962Z-48800-wwlfsu`); Python TOML parsing verified the test dependency (`20261220T073608871Z-48801-rwzb8j`). Exact managed rerun `20261220T073556363Z-47976-lpr5nj` is queued for `-p semio-framework-job --features testkit --test original-native-progress receiving_floor::scoped_typed_observation_reports_actual_receipt_and_retains_refusal -- --exact`; its outcome is pending.

SHA-256: Job Cargo.toml `403f3f61a3dd7ef2fe9b4bed998a6db4193755ab7014b328798dba4f2c6f1a24`; `source-child-return.rs` `4bc9c03fe142702f4fb31c887e33a42c8400b0e7287e68f2622fd24c3591a954`; `stock-relief.rs` `49c6b40fce7159bef9ff226f91dc8bcab77cda1487ecd24c9798c120483308be`.
