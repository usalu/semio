# Missing Native Admission First Asks

At 23:39 Berlin the active source `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts:27` imported `firstAsksV1` from `./🥇️first-asks/🟦️.ts`, but that directory did not exist. A bounded search of the native-build subtree found no other `first-asks` path or definition. The owner calls the result at lines 735, 824 and 1181, including `take` and `release`, so removing the import alone is not a repair. Neighboring waits and scheduler modules have no evident replacement export.

The admission source mtime was 23:11:48 and its containing directory 23:30:25 Berlin, consistent with recent concurrent source changes but not evidence of intent or a completed move. No replacement implementation or intentional removal was established. No build or product edits were performed.

## Hint Directory and Key Scope

The component pass supplies `inputEnvironment.SEMIO_HOST_CAPACITY_DIRECTORY` as `hintDirectory`, so this is a shared host-capacity scope. `unitKeyV1` encodes package, crate, target, effective profile and LTO, optional codegen units, and sorted crate types; it adds package version only for build scripts. It does not encode checkout, pass ID, or owner/run identity. Therefore the unit key alone does not isolate first-ask ownership across independent concurrent owners.

`writeCargoPeakHintV1` uses a separate policy-defined subdirectory and validated package filename. It reads a prior package peak, writes a PID-suffixed temporary file and renames it, swallowing errors as a best-effort high-water hint. That implementation does not establish an atomic first-ask ownership or safe concurrent release protocol. Any durable first-ask design must define its own lifecycle, namespace and concurrent-owner semantics.
