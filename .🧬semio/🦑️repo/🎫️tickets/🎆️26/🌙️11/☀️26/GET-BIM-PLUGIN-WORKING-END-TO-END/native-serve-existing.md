# Native Serve-Existing Route

Command: `repo ./📜️script.ts dev playground <plugin> native <prototype|release> --serve-existing`.

## Design
- Launch-only twin of the build route. It never calls `preparePlaygroundModels`, the descriptor emitter, `buildNativeRenderer`, `buildPlaygroundNativeHost` or cargo. Native entrypoint `runRunScript` was already launch-only (`withNativeRuntimeV1` + `withNativeRendererBinaryV1`/host artifact), so the route skips only the preparation passes.
- Flow (`serveExistingNativePlaygroundV1`): published catalog (no regeneration; receipt currency checked) -> retained playground session (no staging) -> per plugin retained model state (head, publication files, source verdict via shared `retainedNativeModelStateV1`, also now used by the build route) -> renderer: native host artifact exists, or published cargo executable probe (`PublishedArtifactAbsentV1` = absent) -> pure plan -> `publishNativePlaygroundRuntimeV1` (copies retained models, runs `verifyModel`/receipt checks, applies the stale policy again) -> `runRunScript`.
- Stale policy is the build route's: `SEMIO_DEV_STALE_COMPONENT_POLICY` refuse (default) or serve. Stale models/catalog under serve launch with a warning naming them. Unattested, missing and incomplete are always refused.
- Typed refusal `NativeServeExistingRefusalV1` (codes: catalog-missing, catalog-stale, session-missing, model-missing, model-unattested, model-stale, renderer-missing; subjects name the plugins), messages in the schema. Precedence is fixed by the planner (model problems before renderer).

## Schema-first
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json`: `serveExistingFlag`, request property `serveExisting`, rule: only renderer native, never with sourceCut, publishedEmitter or freshLane.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🚀️serve-existing/🧬️schema/🔣️.json`: refusal messages, Facts, Verdict, Case.

## Files
- Edited: `🌱️birth/📨️playground-request/🟦️.ts` (flag parse), `🎮️playground/🟦️.ts` (route, branch in `serveRootPlaygroundV1`, usage text, model-state refactor).
- New: `🎮️playground/🚀️serve-existing/🟦️.ts` (planner, refusal), its schema, tests `🧪️tests/🟦️.test.ts`, fixtures `plan.json` (14 cases) and `request.json` (10 argv cases).

## Tests
`repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🚀️serve-existing/🧪️tests/🟦️.test.ts`: 3 pass. Ajv validates fixtures and requests against the schemas as the third-party oracle. The heavy birth test file (1.6 GB) was not run because the host memory warden cancelled it; `bun build --no-bundle` transpiled the playground file.

## Not verified
No cargo, no `dev playground`, no end-to-end launch; the facts collectors (`serveExistingNativePlaygroundV1`, `nativeRendererPublishedV1`) are untyped-checked by tsc and untested live. The graph/native caller capability path (`rootDevPlaygroundFreshCapabilitiesV1`) still prepares generated prerequisites scan arguments for native; they are cheap but unused by this route.
