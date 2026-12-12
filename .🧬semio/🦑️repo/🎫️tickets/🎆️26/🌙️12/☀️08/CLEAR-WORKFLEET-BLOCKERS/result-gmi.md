# GMI: split owner derivation into a target half and an input half (12/11)

## Done
- `discoverBuildOwnerAdmissionFactsV1` (`🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs`) now has modes: `split` (default, composes the two halves and joins them with `mergeOwnerAdmissionFactsV1`), `inputs`, `targets`, `whole` (the old single pass, exported as `discoverBuildOwnerAdmissionFactsUnsplitV1`, kept as the oracle). One function body, so the source-fragment tests keep working.
- Input half (keyed owner + targets + inputs): declaration, catalog targets, normalization, then only the expansion of the requested inputs and the scan of their patterns. It skips the command-source closure, package/native closure and compile closure. Answer: `observedFiles` plus `inputEffects` (new schema def `ownerInputEffects` in `🧬️schema/🚪️admission.json`, optional `inputEffects` on `ownerFacts`).
- Target half (keyed owner + targets + effects): everything else. The coupling points are now explicit through the effects:
  - `projectWithDefaults(..., inputNames)`: gets only the project-specific names (not the policy or standard groups `default/production/native*...`, unless the project declares them), so `[default]`, `[default,nativeSources]`, `[default,nativeSources,nativeTestSources]` have equal effects and share one target half.
  - `nativeObservation({requestedInputs})`: `effects.requested`; `dependencyInputs`: effect carets are added before the second native check.
  - `providers` filter: provider paths stay in `names`.
  - requested carets/project inputs/declared compile entries: carried in `effects`, applied by the target half.
- Load (`🕸️graph/📥️load/🟦️.ts`): `run` asks through the new `🧩️owner-halves/🟦️.ts` (`askOwnerHalvesV1`, `ownerQuestionSuffixV1`): two memo entries per request, suffix `owner\0JSON(["inputs",targets,inputs])` and `owner\0JSON(["targets",targets,effects])` (owner stays the prefix, checkpoint/exchange/heavy detection unchanged). Farm request schema gets `half` and `effects` (`inputs` now optional); the deriver dispatches on `half`. `[graph-owner-stale]` request carries `half`. Memo format hash changes with the sources, old memo rows become misses (no shim).
- Types: `BuildOwnerInputEffectsV1`, `inference/🟨️.d.mts`, `owner-discovery/🟨️.d.mts`.

## Verified by running
- New: `owner-discovery/🧪️tests/✂️split-halves` 3/3 (split equals unsplit JSON on 9 owner/input cases incl. caret and pattern inputs; three framework-rs-style input sets have equal effects and equal target half; input half names its files and nothing else) and `load/🧩️owner-halves/🧪️tests` 3/3 (real `observeOwnerFactsMemoizedV1`: `[default]` then `[default,nativeSources]` then `+nativeTestSources` derives target half once and input half each time; stale input row re-derives only the input half; stale target row only the target half; result equals unsplit).
- Passing: farm children 4/4, admission 20/20, observation 4/4, stale-report, catalog-producer, observed-catalog, source-discovery, native-scope. `repo typecheck` on load, owner-halves, split test, owner-discovery: 0 errors, 0 drift.
- Adjusted for the new API: injected the new load helpers into the extracted-load harnesses (stale-facts, repair-rounds, seal-under-churn world, inventory fakes), source-demand `commandTargets` port, owner-names/observation tests call mode `whole`.

## Not done / pre-existing red (not caused here)
- Extracted-load harnesses (stale-facts, repair-rounds, seal-under-churn) fail before reaching my code: `createPartialSegmentWriterV1` / `useWorkspaceAnalysisStoreV1` missing in their fakes (stale vs other lanes' edits). Not fixed.
- source-demand 11 fails (`targetWorkClassV1`, `authored is not defined`, ...) and owner-names (`Object.entries(normalized.targets)` on a mock) are fixture drift of the fragment tests; heavy-child 2 fails on spawn count (child never spawned under the load of this host), facts equality assertions before it pass.
- No end-to-end timing of `repo show projects`: needs the graph service to run the new code. Input half still re-runs normalization once per distinct input set (no closure); per-target row-level split (GMO item 3) not built.

INSTALL REQUEST (GMI): `🕸️graph/📥️load/🟦️.ts`, `🕸️graph/📥️load/🧩️owner-halves/🟦️.ts`, `🕸️graph/📥️load/🔬️stale-report/🟦️.ts`, `🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs` (+ farm deriver and schema), `🧬️schema/🚪️admission.json`, `🕸️graph/🚪️admission/🟦️.ts` (graph service restart; memo format changes, first run re-derives).
