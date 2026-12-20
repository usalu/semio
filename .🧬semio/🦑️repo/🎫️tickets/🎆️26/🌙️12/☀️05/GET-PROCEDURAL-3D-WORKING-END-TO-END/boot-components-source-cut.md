# Boot-components source cut

Root cause: `preparePlaygroundModels` (playground `🟦️.ts`) builds the native transpiler and the descriptor emitter from the managed run-source snapshot (`source.root`) but passed no held lane authority. The compiler lane request therefore carried none of `sourceCut`, `ordinarySourceCut`, `releaseSourceCut`, while `sourceCutRequiredV1` holds for a snapshot, so `requireHeldSourceCutV1` refused with `compiler.original-source-cut-required`. Boots passed earlier only because the transpiler/emitter were already current. The ordinary lane existed only for the descriptor emitter (driver closure); the artifact producer (native transpile) had no ordinary lane at all, and the driver-stages transpile call (`options.preparedCut?heldSource:undefined`) had the same hole for ordinary snapshots.

Fix: ordinary lane generalised to the artifact producer and threaded.
- compiler `🟦️.ts`: ordinary authority no longer restricted to `descriptor-emitter`.
- native-build `🟦️.ts`: new option `artifactLaneOrdinary` (verified against source root, mutually exclusive with other cuts, mapped to `ordinarySourceCut`); text `artifacts.exact-held-artifact-lane-required` (en/de) added.
- native-transpile `📜️script.ts`: `ensureNativeTranspileV1` takes `artifactLaneOrdinary`.
- playground `🟦️.ts`: transpile and emitter are built inside `withOrdinaryDescriptorLaneV1(workspace, source.root, source.digest, ...)`.
- driver-stages `🟦️.ts`: snapshot transpile wrapped in the ordinary lane.

Tests: `release-source-lane.{json,test.ts}` (new case: ordinary cut on artifact producer), `ordinary-descriptor-lane.test.ts` (source threading assertions): 5 pass. Pre-existing unrelated failures: 2 in driver-stages `run-source.test.ts` (extracts `captureComponentRunSourceV1`, untouched).
