# Native Wgpu example gate and validation

A matching operation document effect is held in one native waiting slot until the exact successful one-effect terminal and sequence/attempt match. The effect result page is acknowledged independently by the kernel turn; waiting returns to the pump, and unrelated batches can progress. A missing terminal expires after 12 seconds only while it is still missing. A ready witness is not timed out while another load uses the sink. Cancellation, resync, fault, supersession, receiver change, duplicate effect, mismatched witness or failed refresh cannot publish the selected example. A matching load is committed to active_example_id only after its exact post-refresh receipt. Native startup uses a separate candidate and the same dispatch; native picker and shell-command early writes are removed. Browser selection branches remain in place.

Two matching effects in one batch are both observed before delivery; the second refuses the choice, so the first is dropped at admission. A distinct unrelated effect remains unrelated and follows the original ordered batch: it proceeds after a successful prior load; as before, following effects in a refused batch are discarded as dependent work. Independent batches continue while the choice waits. Receiver binding clears the parked load, returns its abandoned session so the caller settles agent follow-ups as failed, and cancels active slots. Superseding a running choice signals its cancellation token.

The 64 retired-identity limit remains a usability limit: successive successful selections also consume tombstones when superseded, so a later admission can refuse after 64 supersessions on one receiver. The terminal witness, observed effect token, and post-refresh receipt establish that this host saw one matching effect and its successful terminal. Guest publication pushes the typed effect and records the witness in plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs; the native app pops the outbox in plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs and reactor serialization is in plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs. The generic result-page ACK proves page transport, not an explicit final host-ingress closure or duplicate exclusion for that exact effect identity. Browser registry discards a claimed effect on close, but that cannot be transplanted without the corresponding native exactly-one-handoff proof. Until native effect outbox/transport proves no future duplicate for the identity, or a guest-authored effect purpose/closure authority supplies equivalent classification, evicting a completed tombstone could cause a delayed duplicate to be treated as an unrelated load. No eviction was added.

Validation: web-tree-sitter parsed all 24 listed Rust files (20261228T054738285Z-34763-m9q51w). A source scan checked the sole PluginState literal, ShellRenderedRefresh constructors, DeferredDocumentLoad patterns, refresh_app_catalogue and refresh_ui_rendered call sites, and native/browser cfg branches. This is grammar and source review only. No Rust compilation or tests ran while native build capacity was occupied. The shell laws use fixture result pages and injected load completion/receipt boundaries; they are not a mounted guest-to-sink execution.

Suggested native checks after capacity is available:

`repo test-rust -- semio-renderer-wgpu-shell-surfaces::staged_surfaces__component::example_choice::tests::native_page_requires_canonical_single_success_for_exact_operation semio-renderer-wgpu-shell-tests-docs-1::time_travel_tests::publication_pump_observes_exact_choice_before_delivering_effect semio-renderer-wgpu-shell-tests-docs-1::time_travel_tests::typed_example_dispatch_admits_exact_birth_and_refuses_full_retirement_cache semio-renderer-wgpu-shell-tests-docs-2::local_folders_tests::example_load_waits_for_terminal_without_starting_the_sink semio-renderer-wgpu-shell-tests-docs-2::local_folders_tests::missing_terminal_expires_parked_choice_without_selection semio-renderer-wgpu-shell-tests-docs-2::local_folders_tests::duplicate_choice_effects_in_one_batch_refuse_before_loading semio-renderer-wgpu-shell-tests-docs-2::local_folders_tests::receiver_change_discards_the_parked_example_load semio-renderer-wgpu-shell-tests-docs-2::local_folders_tests::example_selection_commits_only_after_exact_successful_refresh_receipt`

Also run an actual mounted guest operation through its effect ACK, both arrival orders, real document sink and full refresh, including catalogue refusal history, cancellation, resync and instance retirement. Confirm receiver lifetime cannot be reused without an observed bind transition.

Shell files in this coherent slice:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/example-choice.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/example-choice.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/document-load-receipt.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧵️shell-async-runners/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧩️session-and-topology/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🧭️pumps/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/🎯️shell-hit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/🧬️component/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🐙️state/🧩️session-and-topology/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧩️session-and-topology/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🥾️boot/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-local-folders/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-chord-example-role-parity/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-time-travel/🪟️reveal-indicator-and-refusals/🦀️.rs`

Transport files from the preceding custody slice:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📡️kernel-protocol/📥️lifted/📬️kernel-replay-client/📄️typed-result/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/typed-page.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/📡️js-calls-and-operation-publications/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs`
