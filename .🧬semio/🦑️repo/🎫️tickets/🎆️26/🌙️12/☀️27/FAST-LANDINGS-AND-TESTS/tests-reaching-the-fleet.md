# 📡️ Tests that reach the real fleet or a real service

Read on 2026-12-27, nothing run. `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `RC` = `L/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts`, `OA` = `L/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts`. The call scan used a copy of the sources read earlier the same day.

## 0. The leaks case
`🕵️leaks/🟦️.ts:159` sets the three endpoint variables to `""`. Empty counts as unset (`L/🏗️build/🌐️remote-execution/🧭️endpoint/🟦️.ts`, `filled`), so the resolver goes on to the **fleet facts of the checkout**: `compile()` passes `...process.env`, the test start sets `SEMIO_WORKSPACE_ROOT=<checkout>` (`🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🏃️run/🟦️.ts`, environment composition), and `<checkout>/.cache/f/cache-facts.json` names the scheduler.
Path: `writeUnitCostV1` makes the unit expensive → `offloadGateV1` → `final()` (`OA:352-356`) → `awaitFleetFitV1` (`OA:326-335`) → `fleetSchedulerGetV1` (`OA:103-117`) → `resolveRemoteExecutionEndpointV1` → a **signed** `GET /v1/fleet/idle` to the real scheduler. It answers 0 free slots, the test polls for `finals.waitMilliseconds` (30 s), and the line says `gate:final-wait`, not the expected `gate:fleet-unavailable`. With a free slot it would go on to offer the unit.

## 1. Ways to the real thing when the environment names none
| # | Way | Where | Reaches |
|---|---|---|---|
| 1 | `SEMIO_WORKSPACE_ROOT` (set by every test start and build) → `.cache/f/cache-facts.json` | `RC:50,58-61,70-76`; `🧭️endpoint/🟦️.ts` `resolveRemoteExecutionEndpointV1` | scheduler, remote cache endpoints |
| 2 | Same facts → cache endpoint, instance, access filled in | `RC:97-107`, `RC:229-232` | remote cache |
| 3 | Signing with the checkout's own identity (`.cache/f/identity`), no token needed | `RC:146-156` | authorised reads, submit, write |
| 4 | **Walk up from the current directory** to a `.cache/f/machine.json`; the scratch preload puts every temporary folder inside the checkout, so this finds the checkout from a temporary folder too | `OA:219-221` (used at `OA:106`), `L/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🌐️environment/🟦️.ts:22-24,29` | all of 1-3 and 5 |
| 5 | `.cache/f/machine.json` → store root of the fleet (shared mount) | `RC:64-67`; refresh `RC:296-300` also **registers the machine's identity in the group store** (a write) | fleet store |
| 6 | Three different precedences for "which root": `OA:106` (`SEMIO_WORKSPACE_ROOT` first), `🚀️offload/🟦️.ts:176` (`SEMIO_UNIT_CACHE_WORKSPACE_ROOT` first), `OA:208` | | a test that sets only the unit-cache root still asks the real scheduler |
| 7 | Capacity ledger `~/Library/Caches/semio/host-capacity` unless `SEMIO_HOST_CAPACITY_DIRECTORY` | `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts:26-31` | machine capacity broker (the test preload sets a private one with `??=`, so an inherited value wins) |
| 8 | Inherited from a surrounding build: `SEMIO_BUILD_BROKER`, `SEMIO_BUILD_PASS`, `SEMIO_OFFLOAD` | unit cache | the running build's broker |
| 9 | Build service mode defaults to `auto` | `L/🏗️build/🏡️resident/🚪️client/🔁️repo/🟨️.mjs:7-16` | resident service of the checkout |
| 10 | Change journal: connects, and **starts the service** when none runs, for whatever root it is given | `L/🏗️build/🏡️resident/📜️journal/🟦️.ts:301-305` | resident journal |
| 11 | `health.json` of the replica | `L/🏗️build/🪪️graph-state/📥️replica/🟦️.ts:20-26` | replica daemon (read only) |
| 12 | A spawned `repo` is the installed binary of the machine | `🛰️sidecar/🚦️ready/🟦️.ts:1470` | everything a build reaches |
ssh and mesh variables (`SEMIO_FLEET_GROUP`, `_NETWORK`, `_NFS_HOST`) are removed by `repo test-file`; I found no test way to another worker by ssh. The graph server's discovery I did not follow.

## 2. Which tests get there
### Certain (code read to the request)
| Test | Does | Effect on the result |
|---|---|---|
| `🕵️leaks:159` | asks (idle slots), up to 30 s; offers if a slot is free | wrong placement line, or a timeout |
| `🕵️leaks:166` | asks: `placeFleetOnlyV1` lends a job slot first and `lend` calls `fleetIdleSlotsV1` | the expected answer comes from a check before any request, so it holds; a slow or silent scheduler can use up the 20 s |

### Possible (the call and the inherited environment were seen, not every branch)
| Test (under `L/⚡️caching/🦀️cargo/🗃️unit-cache/` unless said) | Could | Why |
|---|---|---|
| `🧪️tests/🆔️metadata`, `🧪️tests/attempt.test.ts`, `🩺️stage/🧪️tests` | ask; offer and publish | `wrapRustcV1` with `SEMIO_OFFLOAD` default `distribute`, unit-cache root removed or unset, so `SEMIO_WORKSPACE_ROOT` decides |
| `🧪️tests/🌍️cross-root`, `🧪️tests/🖼️frame`, `🧪️tests/🔭️cutoff`, `🧪️tests/🪪️cut-identity` | ask | they name a temporary unit-cache root, so no offer (way 6), but the gate still asks |
| `P/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/{🎭️stub,📸️snapshot,🛑️cancellation,🦀️real}` | ask for the fleet's width | `runNativeBuildDriverV1` with the process environment |
| `L/🏗️build/🚢️fleet-status/🧪️tests/🛡️guard/📥️worker` | ask | `repo fleet status --detail` with the process environment |
| `P/…/🧩️component-pass/🧪️tests/🧶️feature-unification`, `🛍️products/💻️os/…/📇️registry/📥️runtime`, `zz-parent-grant.test.ts`, `testkit-feature-gate` | ask, offer, take slots, **publish units** | a real `repo cargo` build or query in this checkout |
| tests that run `repo run` or nx against the checkout | talk to or start the graph and build services | ways 9, 12 |

A falsified result looks like: another placement or outcome line (the fleet answered), a `fleet-hit` where a `miss` is expected (a unit some machine published), a wait of 30 s to 10 min, or a failure when the fleet is down. Tests with their own server and their own facts in a temporary root (most fleet tests) are not affected.

## 3. One way to cut tests off
**Existing switches, none enough alone:** `SEMIO_OFFLOAD=never` (stops the gate's questions, not the cache, not `fleetQueueV1` or a direct offload session), `SEMIO_UNIT_CACHE_REMOTE=off` (unit cache only), `SEMIO_FLEET_STORE_ROOT=/dev/null/semio-store-unreachable` (store only, `RC:65`), `SEMIO_BUILD_SERVICE=off`, `SEMIO_GRAPH_SERVER=off`.

**Proposed:** one variable, `SEMIO_FLEET_ABSENT`, a JSON list of checkout roots whose fleet state does not exist for this process tree. One function `fleetStateFileV1(root,name)` in `RC` returns nothing for those roots, and the three readers use it: facts (`RC:70`), machine file (`RC:64`, `readFleetMachineV1`) and identity keys. With no facts, no machine file and no key there is no endpoint, no store and no signature, whatever way 1, 4 or 6 found the root.
- **The test start sets it** for every test: in the fence preload, from the same roots the write guard computes (checkout, live root), next to `SEMIO_BUILD_SERVICE=off` and `SEMIO_GRAPH_SERVER=off`. It is inherited, so `repo` children of a test are cut too.
- A test with invented facts in a temporary root keeps working: only the named real roots are cut. A global "no fleet" switch would break some forty of those.
- **Exceptions:** I found no test that needs the real fleet for correctness. The real builds (`🧶️feature-unification`, `📥️runtime`) would lose the remote cache and get slower; if that matters they are the two entries of an explicit list, each with `read` access only.
- Rust readers of the same files (`repo cargo` gate) must honour the variable too; I did not look at them.
- Not covered: the capacity ledger (keep the private directory, but set it unconditionally, not with `??=`), the broker variables (remove them at test start).

## 4. First repair of the leaks case (proposal only)
In the two tests at `:159` and `:166`: set the state variables aside (`setAsideMachineStateV1`), then give `compile()` `SEMIO_WORKSPACE_ROOT: cwd` besides the empty endpoints. The temporary root has no facts, so the gate finds no scheduler: `:159` gets `gate:fleet-unavailable` at once. Setting the state variables aside comes first because, with `foreign-root-stage`, naming a temporary folder as the workspace root would give it the live state inside a snapshot. Once section 3 is built, both lines can go.

## 5. Built: `fleet-absent-stage` (`fleet-absent-stage.py`), after `foreign-root-stage` and `test-state-guard-stage`
- `SEMIO_FLEET_ABSENT` is defined in `L/🏗️build/🌐️remote-cache/🛰️fleet/🧬️schema/🔣️.json` (`Absence`), read in `🛰️fleet/🕳️absence/🟦️.ts`. Readers: facts, store root, group id, machine file, signer, document signature, group view; the refresh returns `absent` before any read or write; an identity of an absent fleet is never made or renewed.
- A process no test started (no `SEMIO_TEST_ARTIFACT_DIR`) that meets it says so in one line. It takes effect there too: it only takes away.
- Not set by it, as proposed earlier and still open: `SEMIO_BUILD_SERVICE=off`, `SEMIO_GRAPH_SERVER=off`, an unconditional private capacity directory, removing the broker variables.
- A test that needs the real fleet: none exists, so no mechanism was built; the rule is in the schema description.

**"Which checkout", three orders (follow-up, not changed):** `L/🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts:106` (`SEMIO_WORKSPACE_ROOT`, unit cache, fleet root, walk), the same file `:208` (`SEMIO_WORKSPACE_ROOT`, fleet root, walk) and `🚀️offload/🟦️.ts:176` (`SEMIO_UNIT_CACHE_WORKSPACE_ROOT`, fleet root, caller's).

**Rust programs that read fleet state and do not know the variable** (none built; `⌨️cli` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli`):
- `⌨️cli/🚪️entrypoint/🦀️.rs:12-20`: every `repo` call reads `machine.json` and checks whether the store's server answers (a network question).
- `⌨️cli/🧭️repo-cli/📊️execution-status/🦀️.rs:33` (cache facts), `⌨️cli/🧭️repo-cli/🦀️.rs:310` (remote cache status).
- `🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🦀️.rs:165`: claims go to the fleet store named by `machine.json`: **a test that runs `repo claim` against this checkout writes to the fleet**.
- Replica verbs and identity (`⌨️cli/🧭️repo-cli/🚦️verbs/🔁️replica-verbs/`), replica verify and relocate, fleet archive adoption, dashboard fleet (`🎛️dashboard/🌀️daemon/📊️fleet`, `📊️fleet/📂️store`).

## 6. Added to `test-state-guard-stage`: no self-reinstall from tests
The test preload sets `SEMIO_REPO_SELF_REINSTALL` to `off` unless set (name and value from `🔁️reinstall.json`), and `withCleanEnvironmentV1` in `L/🏗️build/🔬️test-file/🏃️run/🟦️.ts` does the same for every `repo test-file` child, all runners. Not in `testFileChildEnvironmentV1`: it does not reach the Python oracle, and `🔬️test-file/🧪️tests/🟦️.ts:544` expects it to add nothing. No tool rebuild. By reading the lines that name the variable in the listed tests, each passes its own value in an explicit environment; none relies on it being absent.
