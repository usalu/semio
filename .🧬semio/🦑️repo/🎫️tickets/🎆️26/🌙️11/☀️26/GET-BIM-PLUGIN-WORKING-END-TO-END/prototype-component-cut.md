# Prototype component cut

Completes the half-done `prototypeComponent` feature that broke `repo ./📜️script.ts dev playground bim react prototype` at stage boot-components (missing export `requirePreparedPrototypeComponentV1`, unsupported third argument of `componentStageTargetV1`).

All paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/`.

## Files changed

- `🧑‍💻dev/🧩️contribution/🧬️schema/🔣️.json`: schema-first closed `DevPrototypeComponentV1` def (version const 1, pluginId, componentPackageId, productionPackage, alternatePackage, manifest ending `Cargo.toml`, outputName `*.wasm`, variants, apps; unique non-empty arrays) and optional `prototypeComponent` property.
- `🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts`: `DevPrototypeComponentV1` type, `parseDevPrototypeComponentV1` (closed, frozen result), wired into `parseDevContribution` (the `stdio-xlsx` contribution previously failed the closed-field check).
- `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts`: new `requirePreparedPrototypeComponentV1(value, invocation, control)`. It validates the prepared cut, takes the variant of the held playground request, loads that variant's dev contribution via the playground catalog and returns its `prototypeComponent`. It returns `undefined` when the variant has no contribution, declares none, or is not in `variants`. When it returns a declaration, `[manifest, alternatePackage]` must be a prepared declaration of the cut, else it throws `Prepared component declaration required`.
- `🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts`: `componentStageTargetV1(repoRoot, manifest, prototype?)`. With a declaration it resolves the alternate manifest, so packageName, wasmOut, crateRoot and ownerRoot come from the alternate crate. It refuses when pluginId, packageId, packageName or wasmOut differ from the declaration.
- `🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`: the two call sites compared `alternatePackage` to the production package name, which can never match. They now compare `productionPackage`.
- Tests: `🔌️plugin/🖨️describe/🧩️component-stage/🧪️tests/prototype-target.test.ts` (substitution, no-declaration and mismatch refusal), `🧑‍💻dev/🧪️tests/🧩️contribution/🟦️.ts` plus fixture `🧑‍💻dev/🧪️tests/🧫️fixtures/🧩️contribution/🔣️.json` (`validPrototype` and `invalidPrototype` rows checked against the Ajv oracle and the TS parser), `🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/prototype-component-graph.test.ts` (the module graph loads and exports the reader).

## Results (`repo test-file`)

- prototype-target.test.ts: 1 pass.
- prototype-component-graph.test.ts: 1 pass. `driver-stages/🟦️.ts` and `held/🟦️.ts` import and `requirePreparedPrototypeComponentV1` is a function.
- contribution tests: the 3 cases that cover the schema (including the new prototype rows) pass. 1 case, "admits only selected-owner factory engine contributions across Bun, Node and Ajv", fails for an unrelated reason. Node 24 strip-only mode rejects a TS parameter property in `🔨️modules/🏃️process/🛑️interruption/🟦️.ts` (`constructor(readonly exitCode ...)`), which another change introduced.

## Notes

- For every current variant, including `bim`, the result is `undefined`: only `stdio-xlsx` declares a `prototypeComponent`, and its alternate crate does not exist yet.
- Not exercised: the held reader with a live prepared cut. Its `undefined` path is covered only through the real `dev playground bim react prototype` run.
- The build plan and cargo passes still use production package names. Substituting the alternate package in the pass plan is out of scope until the alternate crate exists.

## Restore after 20:58 revert

A bulk revert wiped the cut. Restored schema-first from the recorded edits of the earlier agent:

- `🧑‍💻dev/🧩️contribution/🧬️schema/🔣️.json`: `DevPrototypeComponentV1` def and optional `prototypeComponent` property (manifest branch carries `"type": "string"` next to its pattern).
- `🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts`: type, `parseDevPrototypeComponentV1`, wiring in `parseDevContribution`.
- `🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts`: `requirePreparedPrototypeComponentV1`.
- `🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts`: optional third parameter of `componentStageTargetV1`.
- `🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`: both call sites compare `productionPackage`.
- `🧑‍💻dev/🧪️tests/🧫️fixtures/🧩️contribution/🔣️.json` and `🧑‍💻dev/🧪️tests/🧩️contribution/🟦️.ts`: `validPrototype` and `invalidPrototype` rows.

Results: prototype-target.test.ts 1 pass; prototype-component-graph.test.ts 1 pass; contribution tests 3 pass, 1 fails for the unrelated Node strip-only parameter property in `🔨️modules/🏃️process/🛑️interruption/🟦️.ts`. Importing `🎮️playground/🟦️.ts` with bun prints `function`; no other missing exports surfaced in its import closure.
