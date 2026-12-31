# Keys for play's component passes, 31 December 2026

For `play-on-the-fleet`. All read in the code unless marked otherwise. `I` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.

## 1. Crate closure as an input: exists
- The graph gives every Cargo project the named input `nativeSources`; `^nativeSources` adds those of its dependencies.
- The graph already derives a task for each single component this way: `componentBuildTargets` in `I/🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs`, line 88. Inputs: `nativeSources`, `^nativeSources`, the outputs of its prerequisites, the component's descriptor and `🔣️.json`, the wasm tools, the toolchain, the platform.
- It uses the same driver (`🧩️driver-stages/📜️script.ts component --manifest …`). Its comment says a release does not take this task, but the pass tasks of its own project.
- So first compare the two: can a pass depend on these component tasks or take their input list? A second list written by hand would go out of date, as `component-pass-hub` did.

## 2. Only the lock entries of the closure: exists
- `cargoLockInput(manifest, workspaceRoot)` in `I/📥️inputs/🟨️.mjs`, line 136, gives an input `SEMIO_CARGO_LOCK_…`. Its value is the digest of the lock entries reachable from that package (`cargoLockClosure` in `📥️inputs/🔒️lock/🟨️.mjs`).
- A change elsewhere in the hub's lock then leaves the task as it is. The whole `Cargo.toml` and `Cargo.lock` must not stand in the inputs beside it.
- The workspace manifest does hold settings that count for all (profiles, patches, shared versions). How much of it the resolution digest covers has to be looked at before it is left out.

## 3. Units for wasm32-wasip2 in the shared cache
- For targets that begin with `wasm32-`, `lib` and `rlib` units are declared independent of the machine (`hostIndependent` in the unit cache's `🛰️fleet` schema).
- The unit key holds toolchain, arguments, source, digests of the finished dependencies and environment; paths of the machine are replaced. The hub's lock is not in it.
- The final component is a `cdylib`, a linked type, and does not fall under that rule.
- **Not proven:** that a release unit built on one machine is restored on a second. In my recording of 05:54 to 06:28, 287 crates came from two or more machines and none had the same `.rlib`. That may be other profiles or features; the recording does not say.
- **So measure first:** build one component on machine A, the same on B, and count compiled and restored crates in `cargo.log`. Only then is `component-pass-hub-shared` worth having.

## 4. The three points of the proposal
1. One task per component: yes. The rule to change is `duplicate pass workspace` in `component-pass/📋️contract/🟦️.ts`, line 48; "component named by two passes" stays.
2. Own closure as input: yes, with what exists (1 and 2).
3. A shared first task: only after the measurement. It must be keyed by the common crates alone, and the component tasks should not take its output as an input, else one change there makes all of them stale again.

## 5. Found on the way
- `norm` has no component crate since 30 December (deleted by g1-m07, 08:07:50).
- 12 component crates of the hub are not named in `component-pass-hub`: `norm-eurocode-ground`, `norm-product-data`, `acoustic`, `demonstrator`, `nest`, `sourcing` (has its own pass), `stdio-documents`, `stdio-pdf-1-4`, `stdio-pdf-1-7-editors`, `stdio-pdf-1-7-viewers`, `stdio-text`, `stdio-video`.
- Peak memory: only one figure, `semio_plugin_actor_input_wire` for wasm32-wasip2, 2,659 MB. No record of a pass or a browser engine on the hub (3,758 task logs and the memory estimates searched).
