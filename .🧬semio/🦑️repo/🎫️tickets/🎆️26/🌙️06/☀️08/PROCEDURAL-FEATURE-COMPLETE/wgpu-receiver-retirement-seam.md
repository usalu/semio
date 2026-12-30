# Native receiver mapping retirement

The native pool now owns a process-global mapping lease for each exact plugin and globally issued receiver. Both app and extension insertion sites register it. Direct destruction deactivates the parent before removing the mapping, cascaded mappings deactivate during retain, cancelled-turn retirement deactivates its mappings, and realm-close and pool drop deactivate the remaining leases. A lease is monotonic. The shell obtains the exact lease before dispatching a native example action, associates it with the choice frontier, reaps deactivated frontiers on dispatch and pump, and refuses/cancels a choice whose receiver was deactivated. The post-refresh active-example update holds the lease read guard across the actual synchronous write, serializing it with deactivation. Generic fixture choices without a native lease are retained for existing isolated owner tests; the native action path requires one.

The bounded frontier now admits more than 64 sequential retired receiver lifetimes provided each is actually deactivated and the next dispatch or pump reaps it; 64 simultaneous still-live distinct receiver frontiers remain the cap. A process-global checked allocator prevents a new mapping from reusing an old numeric receiver. Unclaimed tagged example effects continue to refuse admission.

This does not authenticate typed-admission provenance: InvocationResult still exposes operationId/generation as generic output, as described in wgpu-native-rebind-frontier.md. The new signal proves only native mapping liveness, not that an invocation is a framework-authored typed birth. Native mounted execution, compiler/type checking, test-fixture compatibility, and >64 complete shell lifetimes remain unverified. In particular existing fixture ProgramBridge actions may need a test-owned mapping lease before they can exercise the native dispatch route.

Existing KernelCloseHandle is not used as the signal: KernelClient::destroy_app drops it on Pending and its terminal registry entry is removed; cascaded descendant receiver mappings can disappear before the parent close finishes. Mapping deactivation is the earlier authority and does not claim that asynchronous actor resource cleanup is finished.

Validation: web-tree-sitter parsed 14 recently touched renderer Rust files without errors, run 20261228T062918511Z-66924-yh3586. Added the pool law receiver_leases_are_exact_monotonic_and_reusable_over_many_lifetimes with a neutral 100-count fixture; it is not an end-to-end shell regression and was not executed. Added owner law receiver_frontiers_include_plugin_identity. Do not start a competing compiler while Flow holds resources. Suggested focused native filters: receiver_leases_are_exact_monotonic_and_reusable_over_many_lifetimes; semio-renderer-wgpu-shell-surfaces::staged_surfaces__component::example_choice::tests; the mounted shell local-folder and time-travel tests in wgpu-native-example-gate.md.

Affected paths:

- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏊️kernel-pool/🦀️.rs and receiver-liveness-count.txt
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏊️kernel-pool/📥️lifted/🗃️kernel-retained-state/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🧩️app-lifecycle-and-realm-close/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🔄️exchange-and-turn-settling/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🚀️turn-dispatch-and-pool-runner/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🧬️component/example-choice.rs and 🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs

AJV independently validated the 100-count fixture and distinct synthetic IDs in run 20261228T063052192Z-70988-nb3ixu; this is not a native lifecycle execution.
