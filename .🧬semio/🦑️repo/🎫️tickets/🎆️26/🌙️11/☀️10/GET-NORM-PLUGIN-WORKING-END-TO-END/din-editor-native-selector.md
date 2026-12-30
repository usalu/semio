# DIN Editor Native Selector

The current editor manifest owns library package `semio-s-artifact-norm-din4108-editor`; its `evaluation_work` module mounts `evaluation_work_tests` under `cfg(test)`. The real native run `20261220T152152840Z-61929-eklqqz` listed exactly these five matching tests, and current source retains their declarations:

- `evaluation_work::evaluation_work_tests::selected_request_routes_only_supported_window_and_unit`
- `evaluation_work::evaluation_work_tests::first_receive_diagnostic_keeps_source_and_window_separate`
- `evaluation_work::evaluation_work_tests::funded_selected_evaluation_replaces_the_committed_window_memo`
- `evaluation_work::evaluation_work_tests::funded_selected_empty_zone_evaluation_replaces_the_committed_window_memo`
- `evaluation_work::evaluation_work_tests::cancellation::funded_selected_receiver_cancellation_preserves_the_committed_memo`

Once the installed `repo` Cargo contract is current, the already-used public managed ingress for this exact library and test-name prefix is:

```sh
SEMIO_UNIT_CACHE=off SEMIO_REPO_SELF_REINSTALL=off repo cargo --configuration=prototype --offload=never --parallelism=1 --store=shared -- test --offline --locked --manifest-path '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml' -p semio-s-artifact-norm-din4108-editor --lib 'evaluation_work_tests::'
```

The prefix is a Cargo test filter, not an `--exact` name: verify the terminal output lists all five with zero failures, and treat any changed test roster as a new selection requiring review. `SEMIO_UNIT_CACHE=off` uses the documented uncached compiler scheduler after the prior unit-cache wrapper stall; it does not skip admission. `SEMIO_REPO_SELF_REINSTALL=off` avoids a duplicate installer and does not relax the contract gate. The last metadata probe still refused at `stale-binary-contract`; no compiler was started by this preparation. The earlier five-test run predated the Store/source identity fix and failed three funded cases, so it is not current passing evidence.
