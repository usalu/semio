# Held Draw Archive WASI Static Preflight

Read the actual `1cbec883be8a` held source. The repaired `admit_archive_abandon` uses public `OriginalConstructionDemand::fits`, the exported `original_construction_settled_quote`, `StepContext::retirement_should_yield`, and `original_turn_ceiling` via the public `StepContext` dereference to `StepLedger`. The fallible prepare closure’s `Fault` converts to the required `OriginalTurnFailure`; the later admitted `built` closure returns the expected value/result type.

The held `PluginRuntime.instances` is a `RefCell<RuntimeInstanceRegistry<Arc<RuntimeAppCell<PA>>>>`, whose `get(u32)` returns `Option<&T>`. `Ref::filter_map` therefore retains a `Ref<Arc<...>>`, which can deref-coerce for `Arc::clone`; the returned `ArchiveAbandon` owns its cloned Arc rather than borrowing that guard. The guard stays within the synchronous admission call, before the next await. `PluginApp` explicitly requires `Send + 'static`, and the original trait object type is unchanged.

No definite error was found in the reviewed signatures or lifetime flow. This is a static preflight, not a Rust typecheck, WASI compile, or proof of all transitive Send/Sync bounds. The genuine guest build remains the authoritative check. No code, process, or held source was changed.
