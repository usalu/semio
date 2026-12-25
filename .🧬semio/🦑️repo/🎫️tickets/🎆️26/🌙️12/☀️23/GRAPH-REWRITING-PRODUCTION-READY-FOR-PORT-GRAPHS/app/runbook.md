# 📓️ Trinity rewriting editor in the browser on this Mac

State of 2026-12-23. `T` is the ticket folder, commands run from the repository root. Only the emitter freshness, engine publications, catalog diagnostics and component closure were checked by running code. The component build, activation and serve have never run here.

## Commands

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GRAPH-REWRITING-PRODUCTION-READY-FOR-PORT-GRAPHS"
BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)

# 1 emitter (host binary, independent of Trinity)
sh "$T/one-cargo.sh" sh "$T/app/build-emitter.sh"
# 2 component, descriptor and catalog (needs Trinity to compile)
sh "$T/one-cargo.sh" sh "$T/app/build-component.sh"
# 3 activate and serve, without the lock (no compile is expected after 1 and 2)
SEMIO_LANGUAGE=en SEMIO_DEV_STALE_COMPONENT_POLICY=serve repo ./📜️script.ts dev playground trinity-rewriting react prototype
# 4 check
"$BUN" "$T/app/e2e.ts"            # or: "$BUN" "$T/app/e2e.ts" german
```

Step 3 is the `trinity-rewriting-react` entry of `.claude/launch.json` (port 6056). Use `repo ./📜️script.ts dev playground`, not `repo dev playground` (blocker g1-m07-340). `repo run @semio-tech/framework-os-dev:dev-trinity-rewriting-react-prototype` needs a sealed project graph, which this machine does not have (`repo show project` refuses with "no serving copy of a sealed generation is published").

## Chain of `dev playground trinity-rewriting react prototype`

Owner: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts` (`serveRootPlaygroundV1`). Paths under `P = .cache/b/p/m/browser/prototype`.

| # | Stage | What runs | Expected artifact | State here |
|---|---|---|---|---|
| 1 | catalog | registry projection | `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/{🚀️playgrounds,🔌️plugins,🩺️diagnostics}.json` | present; `trinity` withheld as `stale-channel` (descriptor 25, host 27), like 73 other plugins |
| 2 | readmission | `components describe trinity --snapshot-sources` (compiles the component), then catalog again | `🌎️hub/🧩️compositions/🔱️trinity/🧩️component/{🔣️.json,🛂️.descriptor.semio}` (tracked files) | required on first start; step 2 above does it under the lock |
| 3 | session | session staging | `P/sessions/trinity-rewriting/` | missing, cheap |
| 4 | generated inputs | missing generator outputs of mounted Rust modules | per module | unknown |
| 5 | renderer engines | wasm packages `surface`, `editor`, `graph` | `P/wasm-packages/<hash>/` | published (`engines-state.ts`) |
| 6 | browser support | preview2 vendor, shard worker, fonts | `P/modules/{🪞️vendor,🧵️shard}/` | published |
| 7 | native transpiler | `semio-native-transpile`, built only when missing | `P/tools/native-transpile/darwin/` | published 12-21, warm |
| 8 | descriptor emitter | `semio-plugin-describe`, rebuilt when its recorded sources differ | `P/tools/descriptor-emitter/darwin/` | published 12-22 but stale (224 of 2171 sources, `emitter-freshness.ts`); step 1 above |
| 9 | boot component | closure is `trinity` only; wasm compile, transpile, optimise, publish | `P/modules/🔱️trinity/` | missing |
| 10 | prepare and activate | verdict on staged components, receipt | `P/runtime/react/trinity-rewriting/activation/🔣️receipt.json` | missing |
| 11 | serve | Vite on 6056; page sets `data-semio-os-ready` or `data-semio-os-error` | `http://localhost:6056` | never run |

## Things that bite

- The emitter goes stale again whenever a framework Rust source it compiled changes, and step 2 then rebuilds it. Run step 1 after the framework edits of the other work packages have settled, or accept the second (incremental) build.
- A host channel change withholds every descriptor again; step 2 is the cure.
- Without `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` a source edit makes the next launch rebuild the component outside the machine lock. With it, the launch serves the old component: rerun step 2 after Trinity edits.
- The lock has no fair order and many waiters. A queued build can wait hours.
- The browser is the repository's Playwright Chromium in `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`; a plain `require("playwright")` looks in the empty user cache instead.

## Browser check

`e2e.ts` scenarios: `opens`, `drawsRuleWithRoles`, `marksMatchesAndShowsResult`, `stepsThrough`, `parameterEditUpdatesPreview` (budget `E2E_PREVIEW_BUDGET_MS`, default 100), `nonTerminatingStopsWhileEditing`, `oscillationStopsAsCycle`, `appliesAndUndoes`, `german`, `keyboardOnly`. Screenshots go to `app/🗑️generated/e2e`. It has only been run against a closed port (browser starts, harness reports). All names are constants at the top, taken from `🗨️messages/🦀️.rs`, `canvases/🦀️.rs` and `📚️examples/🦀️.rs` as they stood; two selectors are structural (`[data-window-id]` to scope a window). Expectations that depend on unfinished behaviour and may need tuning: examples loading through `?example=`, the blank example, the selected element after `Add connected node`, and the demo showing its `label` parameter in the outline of the After canvas.
