# Headless dashboard qualification selectors

These selectors were checked against current Cargo mounts and test declarations. The terminal laws mount their source as `tests` and include the launch, keyboard and session laws directly. The Fleet tests add `fleet_window`. The daemon laws mount socket and process tests under their library module `integration`. Existing dashboard notes record earlier individual probes. This matrix gives the current exact selectors without compiling or executing any fixture during the signed release.

## Terminal control, display and keyboard

```sh
repo --language=en test-rust -- \
  semio-framework-repo-dashboard-terminal-laws::tests::starting_from_the_launcher_sends_the_resolved_registry_launch_with_its_task_label \
  semio-framework-repo-dashboard-terminal-laws::tests::a_missing_launch_replays_with_the_original_epoch_and_sequence \
  semio-framework-repo-dashboard-terminal-laws::tests::a_task_started_from_the_dashboard_speaks_the_language_the_dashboard_speaks \
  semio-framework-repo-dashboard-terminal-laws::tests::fleet_window::fleet_worker_diagnosis_names_the_age_class_in_both_languages \
  semio-framework-repo-dashboard-terminal-laws::tests::expired_prefix_dispatches_the_ordinary_terminal_key
```

These laws drive the actual dashboard reducer, registry resolver, locale state, key routing and fleet renderer on in-memory views. They verify the launcher key sequence and resolved launch fields, reconnect-authoritative replay and receipt-scoped StopLaunch, one EN/DE environment entry in the launch, bilingual fleet readiness and stale observation wording, and forwarding an ordinary key after the leader expires. The terminal outbox and synthetic inbound frames establish UI-side routing.

Add `semio-framework-repo-dashboard-terminal-laws::tests::decoded_terminal_keys_resolve_through_the_keymap_exactly_as_written` for raw ANSI-byte decoding, and `semio-framework-repo-dashboard-labels::tests::every_label_is_complete_in_every_language_with_the_same_placeholders` for whole-catalogue placeholder parity. The decoder test and reducer test together still leave physical terminal input open. [Terminal law mount](</Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🏛️laws/🦀️.rs>)

## Actual local control transport

```sh
repo --language=en test-rust -- \
  semio-framework-repo-dashboard-daemon-laws::integration::a_cancelled_launch_never_starts_the_members_still_waiting \
  semio-framework-repo-dashboard-daemon-laws::integration::a_fleet_watch_streams_compact_snapshots_of_the_store_named_by_the_view_and_stops_on_unwatch
```

The launch law takes the production control run through the local daemon and its wire, asserts the cancellation result, and checks that the waiting member settles without a PID. For the specific UI StopLaunch envelope also add `semio-framework-repo-dashboard-daemon-laws::integration::stopping_a_pending_launch_removes_its_step_before_the_prerequisite_is_ready`. The Fleet law uses real daemon transport and a fixture store to verify the readiness preview, complete metrics snapshot, drill-down, and unwatch. The daemon laws start their own fixture child and local transport, so they require an admitted host even without dashboard UI. [Daemon law source](</Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🌀️daemon/🧪️tests/🧊️integration/🦀️.rs:1104>)

The combined qualification still leaves the whole key-to-process-to-render chain, cross-platform physical terminal behavior, signed artifact provenance for any future test run, real enrolled-fleet eligibility and remote cancellation open. When a host is admitted, check the selected source or promoted snapshot and require one passing exact case per requested selector. A zero-match result does not qualify a path.

The first production MCP call requested all five terminal selectors and reached the ordinary run supervisor. The MCP client stopped waiting after 300 seconds, and Repo cancelled that run with exit 130. The ledger reports all five selectors cancelled and no case results. Broad dev-profile dependency compilation was present in the output before cancellation. Run ID `20261220T131321835Z-70720-0157b2`.

The non-RPC CLI retry `20261220T132212983Z-84976-xy6syc` ran for 118 seconds and exited 1. Its nested Cargo process reported a native capacity-grant custody refusal before any selected dashboard test executed. A bounded scan found no Rust compiler error code. The monitor error currently loses the precise failing validation, so the exact trigger remains unknown. The live test command now preserves a nonzero child exit when the selected binary never reported a result and retains the distinct exact-filter diagnostic when a binary did run. The same scheduler and selection suite passed 24 cases and 170 assertions after the new SQLite-oracle regression failed on the old misclassification. [Grant monitor evidence](dec20-capacity-invalid-grant.md).

The direct native Cargo retry isolated a real laws crate compile error in `20261220T135632396Z-39578-i9hd4f`. The fleet observation law imported its existing fleet-view crate without declaring the dev dependency. Its manifest now declares that exact local crate, and the dashboard laws stanza of Cargo.lock carries that edge. The next `--locked` managed run `20261220T140517839Z-53742-9qrkro` took 35.020 seconds and exited 0. All five named dashboard cases ran and passed, with 140 other cases filtered. The same run passed the native CPU-budget neutral fixture. These test laws exercised the true view state, launch resolver, replay, language, fleet age and key forwarding without launching Dashboard. The separate physical daemon socket tests remain pending.

The local daemon transport qualification finished in `20261220T141155740Z-66786-i7nqmn`, exit 0. Six exact cases passed. The transport cases drive cancelled prerequisite launch, explicit StopLaunch, and watcher subscribe, readiness preview, detail drill-down and unwatch over the fixture daemon socket. The three replay cases cover segment restoration, a clean rerun, and physical removal of forgotten logs using the supervisor's actual scan-and-restore path. This required updating four laws that referred to a dependency's private test-only helper and fixing the configured Fleet fixture path relative to the owning Cargo manifest. No Dashboard terminal process was invoked. Physical terminal acceptance and cross-platform daemon verification remain separate.
