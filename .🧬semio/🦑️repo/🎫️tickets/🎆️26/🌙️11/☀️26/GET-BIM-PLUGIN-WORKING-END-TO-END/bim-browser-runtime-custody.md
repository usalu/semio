# Candidate runtime dependency custody

The held base checkout `11ee309f406c` records the literal root `node_modules` link to the missing generated provider `df12492a533b84669c3a`. Its authenticated row table includes 317 dependency-link rows. The live checkout instead points to provider `031f90bc45d3b2ee5558`; the current provider's ready binding receipt identifies generation `031f90bc45d3b2ee5558dc24def14c9b1fd1f63e83297ef14b49388d1c0d4d39`, with receipt SHA-256 `d7dc96203fa955525e0f3ba6daf1a8291ea3ffa1067f4b903921ed72d7e065f2`. The held and current root lockfile SHA-256 values are respectively `f0901584b41f49065303d16268a763e7f5ba676133d25fce2e895b4ac0a75726` and `bd2b8bb592511fc4f56f04f780663d1015f38f42d7fc3e38da92f82ac84ed4b4`. These hashes alone do not prove compatibility.

The exact candidate ledger preserves baseline link text. The managed stage overlay removes or does not recreate dangling dependency links, so the assembly now restores those captured links in the private overlay before the native expected-digest snapshot. The restoration does not resolve a provider, fails on non-link replacements or symlinked parents, and never modifies the held base. The focused ledger suite confirms missing and mismatched links, unsafe paths, and native capture of a dangling link with the expected digest: 7 tests, 24 assertions passed. A retained link is source identity, not proof the provider exists or is authorized for execution.

The browser capsule currently requires real paths for the candidate root's dependencies. A captured candidate with dangling providers therefore still cannot run browser acceptance. A correct runtime solution must authenticate the candidate's actual dependency recipe and lock inputs, hold the appropriate repo-managed generation and binding leases, and ensure workspace package bindings point into the captured candidate. The existing current-workspace readiness receipt alone does not establish historical candidate compatibility. No live provider was substituted and no dependency install or native job was started during this audit.

The archive smoke decoder now loads directly from the selected held source root; focused tests verify selection and the selected held source imports successfully. The speed browser runner uses the repository capacity grant, with focused tests and an independent SQLite oracle.

The repository's matrix capture path provisions the exact workspace through `ensureRootDependenciesV1`, then obtains JavaScript bindings with `withJavascriptDependencyCaptureBindingsV1` under an issued invocation and resource leases. Generation identity includes the workspace root, toolchain, producer recipe, ownership scopes and input bytes, so an unrelated live checkout's ready receipt cannot attest the private candidate. Provisioning was not launched while native lock resolution waits for capacity.

`verifyCheckoutSnapshotV1` can verify an explicit `bindingProjection` under strict link checking, including projected directories and link targets, while preserving the original captured file rows. The current BIM lane verifier instead observes the entire projected lane as a new digest. Adapting it requires an issued candidate-specific provider, its authenticated binding inventory, and first-party path checks; a projection without those authorities is not a runtime proof.

## Projection verification seam

`verifyBimCandidateProjectionV1(projectedSnapshotRoot, candidateDigest, projection, signal)` checks the candidate snapshot's original receipt and rows with `verifyCheckoutSnapshotV1({strictLinks:true, immutableFiles:true, bindingProjection:projection})`. It refuses projection entries outside `node_modules`, changed or missing projected paths, extra entries, changed source, and a digest other than the supplied candidate pin. Focused workspace tests passed 2 tests and 26 assertions. The supplied projection is only an inventory to verify: it is not evidence that a provider or its first-party resolutions are authorized. Do not treat this helper alone as build readiness.

The repository's exact issued-binding call sequence, used by `withMatrixBindingsV1`, is:

```ts
const {tool}=parseBuildInvocationV1([], effectiveEnvironment);
const original=createNativeBuildCallerCapabilitiesV1(candidateWorkspace, argv, tool, effectiveEnvironment);
const policy=readScriptPolicy({version:1,owner:ownerName,maximumElapsedMilliseconds:0});
await withScriptProcessEnvelope(createScriptProcessEnvelope(policy,original,Date.now()), invocation =>
  withScriptInvocationCapacityV1(invocation,capacityEnvironment,() =>
    withScriptInvocationSignalV1(invocation,signal,issued =>
      withJavascriptDependencyCaptureBindingsV1(candidateWorkspace,issued,
        createIssuedResourceControlV1(issued,policy.owner,0),
        async (bindings,control,generations,providers) => {
          // Establish candidate-specific generation and first-party mapping authority here.
          // Hold this callback across projection construction, verification, and use.
        }))));
```

Before that call, `ensureRootDependenciesV1(candidateWorkspace,rootCommandRegistryV1(),commandId,signal,effectiveEnvironment)` is the repository's provisioning gate; it must run under appropriate admission and against the actual sealed candidate's private clone. The callback's `generations` values expose `generation` and an issued `verify()` method; `providers.acquire(prefix)` pins and verifies an owned ready provider under the same live lease. No recipe, provider or generated first-party mapping has yet been obtained for the unassembled candidate. The existing builder's wholesale lane digest still needs a correctly inventoried projection and original receipt comparison before integration.

## Issued binding contract seam

`withBimRuntimeBindingChecksV1` exercises a scope whose issuer supplies the exact candidate workspace, source binding targets, planned generation identities, leased generation verifiers and cancellation signal. For each projected dependency root, it requires one matching planned provider; each direct projected link must resolve either to its explicitly mapped candidate first-party source or inside that provider. It rechecks source projection, bindings, resolved targets and provider inventory before and after the body while the scope remains active. Synthetic snapshot tests cover accepted candidate mapping, owner mismatch, planned-generation mismatch, a live-source escape, and binding and inventory changes; the workspace suite passed 3 tests and 54 assertions.

This is an injected contract, not an installed provider or a production readiness claim. A production issuer must obtain `readJavascriptDependencyCurrentBindingsV1(..., "planned")` under the repository's issued read custody and correlate its current-input identities with the captured provider scope. `withJavascriptDependencyCaptureBindingsV1` alone checks the selected ready owner's relation and producer recipe but does not establish that its generation matches the candidate's currently planned inputs. The seam checks direct projected links, not every transitive module resolution inside provider contents; a complete production adapter must establish that property before build use. No real candidate provisioning or native build was launched.

## Native planned fields and ownership extraction

`extractBimPlannedBindingsV1` correlates the actual `readJavascriptDependencyCurrentBindingsV1(..., "planned")` shape: every scope must supply a non-null generation and ready-receipt fingerprint, and every source/target binding must exactly match the issued capture and one provider carrying that generation. Missing, duplicate, foreign, extra and inconsistent rows are refused. This is a field correlation function; its caller must supply data from issued custody.

`deriveBimFirstPartyLinksV1` uses the real `withCurrentBunWorkspaceOwnershipV1` scope packages and SHA-256-observed manifest text to map direct projected package names to candidate source paths, with native custody rechecks before and after. An owned tiny fixture exercised the actual repository ownership reader and proved manifest tampering rejected. These are direct links, not a complete transitive resolution audit. The focused suite passed 6 tests and 70 assertions; three language-neutral planned-binding vectors also matched an independent SQLite oracle.

For production, the planned-read context and captured-provider scope still need to share correctly issued store, resource controls and lease lifetime; their source inputs must be matched to the sealed candidate. In addition, `requireJavascriptDependencyInstalledPathsReadV1` verifies installed path names and kinds, not package file contents or symbolic-link targets. Its inventory SHA cannot establish transitive first-party confinement or content integrity. No active build path should use this extraction as complete runtime authorization.
