# Provider closure imports a generated output (`driver-stages`)

## Symptom
`repo run semio-hub-note-component:component:prototype` fails in graph inference with `build.closure.provider-generated-import` (port `driver-stages`, target `@semio-tech/ui-rs:generate`, importers `framework/manifest/mutation-input-schema`, `framework/manifest/host-effects-choices-and-fault-notices`, ...), reference e2853e1a.

## What `driver-stages` is
Not a provider port. It is a declared tool closure (`provider-closures/🔣️.json`, `tools.closures.driver-stages`, view `scheduling`, entry `plugin/build/driver-stages/📜️script.ts`), enforced by `toolClosureGroupV1` in `script-inputs/🟨️.mjs` with the same refusal as provider closures. The designation file `process/providers/🔣️.json` is not involved.

## Root cause
Two edits met on one import path:

1. `driver-stages/🟦️.ts` gained `import ... from "./📸️plan/✅️held/🟦️.ts"` (Dec 4 03:01). `✅️held` imports `requireOwnedPlaygroundSourceCutV1` from `commands/dev/📸️cut`, which imports `rootDevPlaygroundRequestV1` from `commands/dev/🌱️birth/🟦️.ts`.
2. `birth/🟦️.ts` gained (Dec 4 04:15) a dynamic `import("../🎮️playground/🟦️.ts")` inside `rootDevPlaygroundFreshCapabilitiesV1`. The walker follows dynamic imports. `dev/🎮️playground` imports `registry/🎮️playground/🔎️discovery`, which (via `library/📦️packages/typescript/🎮️playground` -> `library/🎮️playground` -> `ephemeralBox` from the framework barrel `📦️packages/typescript/🟦️.ts`) reaches `manifest/📥️mutation-input-schema`, `manifest/🔁️host-effects-...` and `manifest/🤖️generated/*`, which are produced by `@semio-tech/ui-rs:generate`.

Result: the scheduling closure of `driver-stages` contained modules importing generated output, so the owner `@semio-tech/repo-script-providers` could not be inferred. The importers named by the rule were only the symptom; the single new edge was `birth -> dev/🎮️playground`, pulled in through the cut module only to parse an argv.

Verification by a script-local import-graph walk (type-only imports erased, dynamic imports followed): with the `birth -> dev/🎮️playground` edge removed, `mutation-input-schema` and `manifest/🤖️generated` are no longer reachable from `driver-stages/📜️script.ts`.

## Fix (rule untouched)
Request admission moved into its own leaf module, so cut/held consumers no longer import the heavy capabilities module:

- new `dev/🌱️birth/📨️playground-request/🟦️.ts`: `rootDevPlaygroundRequestV1`, `PlaygroundServeRequestV1` (imports only the schema, the validator and `📸️cut-flag`).
- `dev/🌱️birth/🟦️.ts`: imports it, no re-export (no compat layer).
- consumers retargeted: `dev/📸️cut/🟦️.ts`, `dev/📸️cut/🚪️entry`, `dev/🎮️playground/🟦️.ts`, `dev/🎮️playground/📸️prepared`, `dev/🎮️playground/📸️vite-cut`, `dev/🟦️.ts`, `commands/🌱️birth/🟦️.ts`, tests (`birth/🧪️tests/🟦️.ts`, `🎮️cut-route.test.ts`, `📸️cut/🔗️dependencies/🧪️tests/overlay-child.test.ts`) and the cad plugin test `✏️s/🔌️plugins/📐️cad/.../🎮️playground-registration/🟦️.ts`.
- regression: `birth/🧪️tests/🎮️cut-route.test.ts` new case asserts the request module's relative import closure contains no `dev/🎮️playground`, `registry`, `manifest` or `🤖️generated` module. The existing provider-closure fixture test (`provider-closures/🧪️tests/🟦️.ts`, "a provider closure that imports a generated output ... refused") covers the rule itself; the tool-closure branch has no fixture, so it was not extended.

## Results
See the report in chat; test output files are under `🗑️generated/` (`cutroute-test.txt`, `birth-test.txt`).
