# Typecheck after the erasable-syntax sweep

## Why `typecheck` exited 2 with no diagnostics
Not a compiler crash, OOM kill or tsc failure. Runs `20261214T060624745Z-10833-a620hq`, `…065630993Z-59090-e1hi91`, `…075129935Z-15164-huwgmi`.
- The compile ("checking N files") is quick. Before compiling, the tool checks whether generated outputs read by the program are older than their generator inputs (`progress.stale`: `framework-rs:generate`, `ui-rs:generate`, `ui-contract-rs:generate`, `ui-styling-tokens:generate`, `framework-actor-rs:typegen`). Rust crate sources are edited constantly by other agents, so they are always stale.
- The tool then spawns a nested `repo run-many --targets=generate,typegen`. That nested run stalled in the graph phase `source.served`: an endless "Verifying build tools / Preparing build tools" loop with no child CPU. The warden killed it after 40 min without progress (exit 124, `OwnedCommandFailure`).
- A standalone `repo run-many` of those targets hung in the same phase, so it is not specific to typecheck. A later run failed in 3 min with `Exact Original workspace required`, from the reset/opening workspace guard: the nested run is not the original workspace.
- Fundamental tool bug: `🏃️local/🦀️.rs` `execute()` treats a failed `produce-stale` call as fatal (`failure("generate.failed")`) before `compile`. All diagnostics are dropped, and the output contains no error, only the producer failure. Files that read no stale generated output (e.g. `🧊️3d/🟦️.ts`) pass in 85 s.
- Recommended fix (not applied; it needs a rebuild of the native launcher, which this host cannot do): on `produce-stale` failure, emit a notice and continue to `compile`, then flag the result as "generated inputs stale". Also bound the nested run with a short deadline instead of the 40 min no-progress watchdog.

## How it was type-checked instead
`repo typecheck --local --no-importers` passed for `🧊️3d/🟦️.ts` (0 errors, `kernelGeometry`). For everything else the stale gate blocked it, so `node_modules/typescript/bin/tsc` (5.9.3, root tsconfig with `erasableSyntaxOnly`) ran on explicit file lists via `🗑️generated/typecheck/tsconfig*.json` (a deviation from "only `repo`", forced by the tool bug).
Sets: a 43-file sample (enums, storybook, Tree, react, playground, native-build, warden, replica) and all 1889 changed ts/tsx files (`git diff --name-only HEAD`). The second took about 65 s.

## Sweep-caused errors fixed
- `Phase` const-object enums: the numeric enum accepted any `number`; the literal union does not.
  - `✏️s/🔌️plugins/🔋️energy/…/🔲️enclosure/⚡️exchange/🟦️.ts`: 5 TS2345 on `[Phase.X,…].includes(phase)`; cast the array to `readonly number[]`.
  - `🧮️algebra/🔲️dense/🟦️.ts`: same, plus `cursor.phase=value(7) as Phase` (TS2322).
  - `🧮️algebra/🔲️dense/↔️inverse/🟦️.ts`: same `includes` cast.
- Regression by other agents: `🤝️shared-worktree/🔁️replica/🟦️.ts` (4 param props again, TS1294) and `🎓️teaching/…/🧵️pool/🟦️.ts` (1). Re-converted with `erasable-param-props.mjs`.

## Results
- Enums `SectionSpecificity`, `TreeItemCollapsibleState`, PDF `O` enum, `kernelGeometry`, Tree and react files, and the playground, native-build, warden and replica modules: no sweep-related errors (parameter-property field types, `this.x=x` ordering, `readonly` assignments).
- `.storybook/preview.tsx`: no enum errors. Only 6 TS2307 for wasm binding packages that are not built (generated inputs).
- Final tsc after fixes: 1278 errors remain across the changed set. None involve the sweep. They are unbuilt generated modules (TS2307/TS2305), in-flight edits by other agents (store worker, teaching react, graph-identity, command-registry, replica `checkpointCorrupt`, adopt arity) and test typing (process3d presence/stock-edit).
- `node erasable-scan.mjs` over all roots: only the two intentional fixtures remain (`native-config/parameter.ts`, `📁️some/…tsx`), plus the hash-sealed `units/sealed` that is excluded on purpose.
- `erasable-scan.mjs` takes directories only, not files.
