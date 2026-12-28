# 🦀️ A real Cargo probe decides `cargo` on a degraded worker

Stage `~/.local/share/semio/cargo-probe-stage` (after `ready-true-cause-stage`, on `b7-source-stage`; its bases were compared with `b7-source-stage` and are identical). Nothing is landed; no live library file and no worker was touched.

## State in one line
Code, schema, vectors, oracles and tests are written. **Only the Python oracles ran (160 cases, 0 differ, exit 0). No bun test, no typecheck and no real Cargo compile has run.** The one stage test started (the probe tests) was ended on the coordinator's order before it printed a result.

## What changed
Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/`.

- New `🛰️sidecar/🚦️ready/🩹️degraded/🔬️probe/🦀️cargo/`: `🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️vectors.json`, `🐍️.py`, `🧪️tests/🟦️.test.ts`.
- `…/🩹️degraded/`: `🟦️.ts` (decision, `readyCargoOfferedV1`, `readyCargoQuestionedV1`, `readyCargoWhyOfV1`), `🐍️.py`, `🧪️vectors.json` (11 cargo cases), `🧪️tests/🟦️.ts`.
- Requester text: `🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts`, `🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts`, `…/🪪️eligibility/{🟦️.ts,🐍️why.py,🧪️why.json}`.
- **Not yet in the stage:** `🚦️ready/🟦️.ts` and `🚦️ready/🧬️schema/🔣️.json`. They are applied by `cargo-probe-integrate.py` (in this folder) and so far only to the check composition. Once `ready-true-cause-stage` is final:
  `python3 -I <this folder>/cargo-probe-integrate.py ~/.local/share/semio/cargo-probe-stage ~/.local/share/semio/b7-source-stage ~/.local/share/semio/ready-true-cause-stage`
  Until then the stage must not land (its schema law test fails and the loop does not call the probe).

## The probe
1. Cheap checks first, without memory admission: `toolchain` (`cargo --version`, `rustc --version`), `workspace` (`cargo metadata --offline --no-deps`), `mount` (dependency image), `unit-cache` (the **local** one: rust partition mounted and writable). An unreachable fleet cache is only a note (time, address) and withholds nothing (deviation from the brief, coordinator's order).
2. Then `repo cargo --store=shared --configuration=prototype -- rustc --offline --locked -p semio-framework-repo-mcp-front --bin semio-mcp-front-fake-backend -- --cfg semio_ready_probe="<time>"`. A workspace member on the normal route; no source or manifest changes, nothing written by the probe itself. `--locked` is added to the ordered command so the probe can never rewrite `Cargo.lock` (a refusal is `unproven`).
3. Outcomes: `failed` (toolchain check, mount or local unit cache missing, linker message, compiler diagnostic); `unanswered` (memory or turn); `unproven` (everything else, including every refusal before a compiler ran and a 20-min hang); `passed`.

Environment: `readyProbeEnvironmentV1` (no self-reinstall, `RUSTUP_AUTO_INSTALL=0`), `SEMIO_OFFLOAD=never`, `SEMIO_REMOTE_CACHE_UPLOAD=false`; `SEMIO_HOST_CAPACITY_GRANT`, `…_PLAN`, `SEMIO_BUILD_MODE` removed.

### Target, cache and growth (read in the code, not measured)
- `--cfg` after `--` of `cargo rustc` reaches only the selected binary, so the library keeps its unit and may be a cache hit.
- The unit key hashes the normalized compiler arguments (`🗃️unit-cache/🔏️key/🟦️.ts`, `unitKeyV1`; `--cfg` is its own component `cfg`), so every probe is a miss and really compiles and links.
- `bin` is a cacheable crate type (`🧬️schema/🔣️.json`, `cacheableCrateTypes`), so **each probe stores one new entry in the local unit cache** (the debug binary and its dep-info). It is collected by the staleness pass (unused for 7 days, stale or unreached, more than 6000 keys) and by the size bound of the store. At one probe per hour that is at most about 170 entries of a few MB.
- **Fleet cache and upload spool:** switched off with the existing `SEMIO_REMOTE_CACHE_UPLOAD=false` (`🛰️fleet/📡️client/🟦️.ts`: `settings.upload`, which `offerFleetUnitV1`, `shareFleetUnitV1`, manifests, key samples and claims all check). Lookups stay.
- **Not established:** where Cargo puts the output of a `cargo rustc` run with extra arguments (same file every time, or a new directory per argument set in the shared lane). `cargo-probe-once.py` prints the artifact path: run it twice and compare.

### Never worse than today
- Held stage (`native`, `repo-mcp`, `workspace`): only a `failed` probe takes `cargo` away; `unproven` and a starved first probe leave the cheap checks to decide.
- Failing stage: `passed` offers; `failed` withholds; `unproven` leaves the stage row as it is; `unanswered` keeps an earlier proven offer, else withheld until the first `passed`.
- `unproven` endings are counted (count, first, last, cause; reset by `passed`, `failed` or a changed input). From the third in a row the record says the probe itself was refused, and it is reported once per role lifetime and cause as a blocker of the probe (`Cargo probe refused: <cause>`, one blocker for the fleet). It withholds nothing more.

## Which operations need the project graph
`⚙️operations/🔣️catalog.json`:

| operation (capability) | lines | needs graph |
|---|---|---|
| `run` (`run`) | 1215–1220: `nativeGraphRequests` pinned/current task plan, `requires: dependencies` | yes, stays withheld |
| `graph` (`graph`) | 1643–1648: current/pinned graph, `requires: dependencies` | yes (the `workspace` row never withheld it) |
| `typecheck` (`typecheck`) | 1450–1455: `requires: none`, no graph request | no |
| `test-file` (`test`) | 1379–1384: `requires: none`, no graph request | no |
| `cargo` (`cargo`) | 2074–2078: `requires: none`, no graph request | no |

This is read from the catalogue's declarations, not from tracing each handler.

## Decisions
- The probe is asked for **every** failing stage whose row withholds `cargo` and for every held stage. A held stage keeps its needs `repo`, `toolchain`, `workspace` in addition. A failing `dependencies` stage does not question `cargo`, as before.
- Never answered and no memory: code `cargo-not-probed-memory` (or `-turn`, `-yet`), count, first and last time, English and German; never the old `workspace` failure as its reason.
- "Offered before" is tracked in the role: from the previous `ready.json` at start, set by a completed stage plan or a passed probe, cleared by a failed one.
- Waits: passed 1 h; failed 2 min doubling to 30 min; unanswered 3 min doubling to 15 min; 20 % jitter; inputs looked at every minute. Any changed input makes it due at once and restarts the growth.
- While `cargo` is not in question nothing new starts and the memory is kept: a failure record retired for one turn by a source edit must neither kill an attempt nor lose an answer.
- Published as `degraded.cargo` (schema `CargoRecord`); `capabilitiesWithheld` is unchanged in form. A requester's peer refusal (`checkoutPeerWhyV1`) now shows the probe sentence instead of the last stage fault.

## How to verify
All test files in one overlay (rebuilds the composition first):
`python3 -I "<repo>/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" worker-readiness bash "<this folder>/cargo-probe-tests.sh"`
Then, if 5 GB are spare: `repo stage typecheck ~/.local/share/semio/cargo-probe-check-stage`.

**Before landing, on one worker, from the checkout root:**
`python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/cargo-probe-once.py"`
It writes the same crate and runs the same `repo cargo` line (it covers the compile and link, not the cheap checks). Expected: `exit 0`.

## Risks and behaviour to watch
- **Unverified:** that `repo cargo` accepts `rustc` with these words, and that the lint set tolerates the unknown `--cfg` (workspace lints are `warn`, `Cargo.toml:1462`). A refusal is `unproven`: nothing gets worse, but a failing `workspace` stage then frees nothing.
- `--offline --locked` needs a lock that matches; a stale lock in a checkout makes the probe `unproven` there.
- A compiler error in the MCP front counts as proof against Cargo; if the fixture moves, the probe answers `unproven`.
- A role restart loses the probe's memory and counts, and can report the blocker again (the blockers domain keys it on the same summary).
- An attempt may stand in the capacity gate for up to 10 min beside a retrying `workspace` stage.
- Stopping the role kills the probe's process tree asynchronously.
- Still generic: the worker-side refusal "this machine lacks the capability cargo" (race only) and `why-not-ready`, whose detail is still the stage fault.
