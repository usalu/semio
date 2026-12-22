# Sealed kernel downstream root review

The coordinator identified a concrete door-to-kernel defect: `🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts:36` resolves the inherited pin under `partitionRootOfV1(workspace,environment)` but constructs the kernel entry under `workspace`. That owner is being repaired separately.

Read-only review of the normal downstream route found no second concrete store/workspace mismatch. `runDoorV1` adopts and releases its inherited token in the partition store, then passes `sealedWorkspaceRootV1` as the working checkout. `runDoorKernelRoleV1` carries that workspace into `runBuildDoorMainV1`. The later `executeImplementationOnceV1` resolves the pin using `partitionRootOfV1` and passes that store as the first argument of `runPinnedImplementationV1`; therefore its `sealedEntryOfV1(workspace,...)` receives the actual partition store despite the local parameter name. It separately retains the original invocation and control for the child. Partition group verification checks that captured entries share the door's source root.

This is bounded static inspection of the normal command path, not an exercised dependency sync or a proof that all later application imports and workspace ownership checks pass. No source, store, process, or build was changed.
