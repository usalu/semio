# Procedural component admission budget

## Root cause
`semio-hub-procedural-component:component` admits 1097 owners (1093 file edges: the cargo crate closure of the `semio-hub-procedural` cdylib, which pulls the framework, plugin and pack crates), over the default 1000 of `🧬️schema/🔣️.json` in `🕸️graph/🚪️admission/💰️budget`. Its inputs are not over-broad: the crate manifest depends only on `semio-framework-pack`, `semio-hub-procedural`, `semio-plugin`. The sibling `semio-hub-stdio-component:component` has the same shape and already carries a measured row (1351 of 1450).

## Fix
Declared a budget row (owners 1250, observedAtRefusal 1097, about 14 percent headroom, as for stdio) in
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json`.

## Build
Run via `🐚️run-until-settled.sh`, logs `🗑️generated/proc-component-build2.*`. The budget refusal no longer occurs; the run queues at the host capacity gate (graph slice read, 2306 MB requested). Outcome: see the end of this file.

## Aggregate-stale fallback
Entry point if the graph read refuses `build.test.aggregate-stale {"owner":"repo"}`: `writeDerivedConfig(workspace)` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📝️derived-config/🟦️.ts` (rewrites the root `test` aggregate in the caching `📋️project.json`). Not run: `repo run repo-mcp:install` belongs to another agent.

## Build outcome (as of 23:22)
- build2 (22:0x): budget passed, then failed in the graph read with `aggregate-stale {"owner":"repo"}` (peer test-route edit, since gone).
- build3 (started 22:19): plan verified, 1097 owners admitted, `1 stale`; still queued in the scheduler (position 1 to 5, bouncing) behind other builds. No compile has started; no new component yet. Log: `🗑️generated/proc-component-build3.1.txt`; the wrapper writes `proc-component-build3.exit` when it settles.
- Dev-server copy (not the native target): `.cache/b/p/m/browser/prototype/modules/🌀️procedural/semio_hub_procedural_component.core.wasm`, 22:13.
