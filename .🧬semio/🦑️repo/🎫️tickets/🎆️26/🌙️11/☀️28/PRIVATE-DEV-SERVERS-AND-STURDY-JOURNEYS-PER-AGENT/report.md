# 🧭 Private Dev Servers and Sturdy Journeys per Agent

Ticket `26/11/28/PRIVATE-DEV-SERVERS-AND-STURDY-JOURNEYS-PER-AGENT`, goal `🎯aioptimizedrepo`. Source: wave 1127 `proposal-review-worker-speedups-3.md` ("private dev server per agent; journey selectors by schema id"). Coordinated with ticket 26/11/27 FAIL-FAST-MOUNT-HARNESS-AND-ACCESSIBLE-BROWSER-MATRIX-SUITE (its matrix and locator are extended here, not duplicated).

## Why agents broke each other's runs

Three causes, all in the dev serve path (`🧑‍💻dev/♻️activation/🌐️serve`, `🏗️builder/🌐️vite`):

1. **One port per variant.** `serve` bound the catalogue port (`ports.react`, e.g. 6018 for generation3d) with `fixedPort`. A second agent's `serve` found the port taken and *reused* the first agent's server, so both agents' journeys ran against one process. A restart by either agent killed both.
2. **One activation receipt and one module root per variant.** Every serve of a variant watched `runtime/react/<variant>/activation/🔣️receipt.json` and served the shared `browser/<mode>/modules`. Any agent's activation rewrote both, so every serve of that variant reloaded at once.
3. **One compiler-capacity owner.** All serves ran under the owner `vite:activation`.

## 1. A private serve instance per agent

New member `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/` (schema `🧬️schema/🔣️.json`):

- **Layout.** `browser/<mode>/instances/<ownerKey>/<variant>/` with its own `activation/` (receipt), `modules/`, `extensions/` and `🔣️lease.json`. `ownerKey` is the first 16 hex characters of sha256(agent session id). The agent session id comes from `currentAgentSessionV1()` (process ancestry or `SEMIO_AGENT_SESSION`).
- **Lease.** `claimServeInstanceV1` creates the lease file with `wx`. At most one live process holds an instance. When the owner serves again, it gets the running lease back and reuses its own server. A dead holder's lease is taken over. The state goes `starting` → `serving` once the port answers. `listServeInstancesV1` lists every live instance.
- **Port.** The operating system picks a free loopback port (`allocateServeInstancePortV1`), so an instance never takes a catalogue port or another instance's port.
- **Seeding and staging.** `seedServeInstanceV1` clones the shared vendor and shard directories, the installed extensions and every activated component into the instance. Clones are copy-on-write: APFS `clonefile` through `cpSync` with `COPYFILE_FICLONE`, a plain copy elsewhere, never hard links. `stageServeInstanceComponentV1` swaps in one component directory atomically (stage → rename) and rewrites only that component's receipt row. Bytes that did not change stage nothing. The instance's existing activation watcher (`🚀️activation-vite-plugin`) turns the changed row into exactly one per-component `built` event. It sends no full reload and does not restart the server.
- **Wiring.**
  - `ServeScript` now always leases the caller's instance. It seeds the instance, serves on the leased port under the compiler owner `vite:serve:<variant>:<ownerKey>`, publishes `serving` and releases the lease on exit.
  - The Vite config reads `SEMIO_DEV_SERVE_INSTANCE_ROOT` through `serveInstanceRootsV1`, which refuses any root outside the instances partition, and serves that instance's receipt, modules and extensions.
  - Lazy in-server component builds (`🏭️runtime`) stage into the instance instead of the shared root.

## 2. Journeys select by stable schema id and read labels from the product catalogue

- **Label references.** New member `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🏷️labels/`. A journey never spells a label. It names where the product keeps the label, as `<catalogue>:<path>`, for example `ui:ui.common.cancel` or `g3d-examples:examples[sphere-cut-with-torus].label`. `[key]` selects an array element by `id`, `name` or `pluginId`. A leaf is unwrapped through its language, its terminology (`normal`/`beginner`), `native` and `label` levels. Every miss is refused in English and German, naming the place where it happened.
- **Product catalogues.** New member `🧑‍💻dev/🧪️testing/🏷️catalogues/`, schema-first. Journeys read the product's own text sources as they are, with no copy:
  - `ui-chrome`: the shell's UI bundle.
  - `rust-terminology`: the plugin terminology tables (`key: native_en "…", native_de "…", reuse_en "…", reuse_de "…";`, 51 tables in `✏️s/🔌️plugins`).
  - `rust-examples`: example modules (`ID` plus `LocalizedLabel::native`).
  - `json-files`: JSON catalogue folders.
- **Stable ids.** Extended in the sibling's members:
  - `♿️accessible`: a target can carry the product's stable control id (DOM `id` or `data-ui-node-key`). A name is optional when an id is given.
  - `🧮️matrix` schema: a target is `{role, id?, name?}` and needs at least one of `id` and `name`. `name` and `state.text` are label references. Spelled labels (`{en,de}` or plain strings) are refused by both Ajv and the in-repo validator. `admitMatrixLabelsV1` resolves every reference in both languages before any browser starts.
  - Playwright cross-check for id targets: `getByRole(role, {name}).and(locator('[id=…],[data-ui-node-key=…]'))`.
- **Migrated journeys.** Each migration is label-for-label identical, proven by a law test.
  - Play acceptance generation3d (`🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🧊️generation3d/🔣️.json`): `locales[]` with spelled `Value/Wert`, `Cancel/Abbrechen` and `Sphere Cut With Torus/Kugel mit Torus geschnitten` is replaced by `labels` references and `catalogues`.
  - Shell interaction parity journey (`⚖️parity/🧪️tests/🧫️fixtures/🚶️shell-interaction/🔣️.json`): the spelled `labels {en:[6], de:[6]}` become `labelKeys` into the UI bundle.
- **Product inconsistency fixed.** The 3d compute-status chip (`World3dHost/🎯️marquee-and-bridges`) hard-coded "Cancel"/"Abbrechen" and "Loading"/"Wird geladen". It now reads `ui.common.cancel` and `ui.common.loading` from the UI bundle, so the journey's `ui:ui.common.cancel` is the text that is actually rendered. Visible change: the loading text gains the catalogue's ellipsis ("Loading…").

## 3. Only affected journeys run, split across hosts

New member `🧑‍💻dev/🧪️testing/🧭️journeys/` (schema `🧬️schema/🔣️.json`). A suite names:

- the variant and profile,
- the matrix,
- the catalogues,
- the mount (settle time, first-use tour target),
- the shared paths,
- one test file per journey, with its own `touches`.

`selectAffectedJourneysV1` selects a journey when a changed path lies under one of its triggers:

- its own file or its `touches`,
- the suite's `shared` paths,
- the suite or matrix file,
- **the source of every catalogue its labels read**.

So renaming an example label re-runs only the journeys that show examples, and a UI-bundle change re-runs only the journeys that show UI labels. Changed paths come from read-only git (`diff --name-only HEAD` plus untracked files), limited to the trigger paths, never a whole-checkout walk.

Each journey file is a plain bun test, so `repo test-file` offloads files to idle Ready workers. The instance is reachable from the fleet network for the run through the sibling's `exposeServiceToFleetV1` relay. Its origin travels to the worker as `SEMIO_TEST_SERVICE_ORIGIN`, which is already allowlisted in checkout-test.

## 4. One command per app (generation3d first)

`repo run @semio-tech/s-dev-composition:journeys-generation3d` runs `repo ./📜️script.ts journeys <suite>` in os-dev, registered in the os-dev router. Its steps:

1. Select the affected journeys. Nothing affected means nothing runs.
2. Rebuild: the variant's activation, which rebuilds only changed components into the shared build output.
3. Stage into this agent's own instance when it is serving. Only the changed components reload. Otherwise start the instance in-process.
4. Relay the instance into the fleet, then `repo test-file --json` the affected files with `SEMIO_TEST_FILE_OFFLOAD=auto|never|always`.
5. Bilingual verdict per file. Stop a server it started, unless `--keep` is given.

Flags: `--files a,b`, `--all`, `--offload`, `--keep`. Progress and refusals are printed in English or German (`SEMIO_LANGUAGE`).

The generation3d suite is `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/`: matrix, mount journey, and the `examples` and `inspection` journeys.

## Verification

| Law | File | Result |
| --- | --- | --- |
| Lease vectors: Python `hashlib` + closed schema rules oracle, Ajv 2020; lease semantics; port allocation; one-instance staging (other instance and unchanged rows byte-identical) | `♻️activation/🪪️instance/🧪️tests/🟦️.ts` | 6/0 (`repo test-file`, fundamental) |
| **Two agents, two private servers (live):** two real Vite dev servers with the real activation plugin and the real static module mount, two Chromium pages polling the served component; agent A stages a rebuilt component: A gets exactly one `built` event and serves v2, B gets none and keeps serving v1, no full reload, no page reload, both servers stay up, B's receipt is byte-identical | same file, `SEMIO_TEST_LEVEL=long` | 7/0, three runs in a row |
| Label references: vectors, Python oracle, i18next, Ajv, rename law | `📚️library/🧪️testing/🏷️labels/🧪️tests/🟦️.ts` | 6/0 |
| Locator with ids (testing-library oracle) | `📚️library/🧪️testing/♿️accessible/🧪️tests/🟦️.ts` | 14/0 |
| Matrix: label references only, id targets, rename stays green in en and de, drift caught on the stable id | `📚️library/🧪️testing/🧮️matrix/🧪️tests/🟦️.ts` | 19/0 |
| Product catalogues: Python `ast.literal_eval` oracle over the real 412 generation3d terminology rows and 9 examples, migration-equivalence of both journeys, terminology and example renames reach the journeys in both languages | `🧑‍💻dev/🧪️testing/🏷️catalogues/🧪️tests/🟦️.ts` | 6/0 |
| Affected selection over the real generation3d suite (10 vectors + Python oracle), suite and matrix agreement, Ajv | `🧑‍💻dev/🧪️testing/🧭️journeys/🧪️tests/🟦️.ts` | 15/0 |
| Type check of all touched TypeScript files | `repo typecheck` | 0 errors (after fixing 2 test-only errors) |
| `journeys-generation3d` target (`✏️s/🧑‍💻dev/📋️project.json`) | `repo land check` | landed 04:06 via `repo land` (suite-law passed), rollback `stage-journeys-20261128T030609-ab2e58` |

## Status at close (2026-11-28 04:10)

Host state during the whole ticket: load 60 to 99, swap 26.6 of 27.6 GB used, the graph read refused memory (0 to 561 MB free above the 4096 MB floor). That decided what could be run live.

**Verified:** everything in the table above. The live two-agent law ran with plain `bun test` and a scratch preload that points Playwright at the installed Google Chrome 157, because the managed Chromium (`chromium-1248`) is not installed on this Mac. `repo run workspace:deps-browsers` sat for 70 min in the memory-starved graph read and was stopped (my own pids). No repo code depends on that preload.

**Not verified (needs a host with memory headroom):**
1. `repo run @semio-tech/s-dev-composition:journeys-generation3d` end to end. Its activation of generation3d is a procedural wasm build, and a `repo run` here first waits for the graph read. The command's selection, suite, catalogue and label logic is covered by the laws. Its orchestration (activation → stage or start the instance → relay → `repo test-file`) has never executed.
2. The three generation3d journeys against a live app. Their targets come from the code: the navbar example picker is a `combobox` with id `playground.navbar.fixture` (`NavbarExampleSelect`); the inspection tab is `framework.panel.inspection`, whose role `tab` is assumed; the tour skip is `ui.introduction.skip`. A first live run may need small role corrections in `🧮️matrix/🔣️.json`.
3. Fleet offload of the journey files: needs workers with a Playwright Chromium (the sibling found g1-m11 has none).
4. The Play acceptance generation3d test after the migration (it needs the Play serve on :6033).

**Exact commands for the first run on a free host:**
```
repo run workspace:deps-browsers --exclude-dependencies
repo run @semio-tech/s-dev-composition:journeys-generation3d -- --all --offload never
repo run @semio-tech/s-dev-composition:journeys-generation3d -- --files ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🍩️sphere-cut-with-torus/🦀️.rs
```
Then run the same command from a second agent session at the same time. Each agent prints its own `[dev] serving generation3d for agent <id> at http://127.0.0.1:<port>`.

**Behaviour changes peers should know:**
- `serve` no longer binds the catalogue port unless the caller sets `S_OS_PORT`. `ensureDevServe` and the two-human harness set it, so they keep working; everything else gets an OS-chosen port. Read the origin from the instance lease or the `[dev] serving …` line.
- The compute-status chip's loading text now reads "Loading…" / "Wird geladen…" (catalogue text, with ellipsis).

**Follow-ups:**
- Forms acceptance (`🎭️acceptance/🧫️fixtures/📋️forms`) still spells about 13 labels. "Title", "Next", "Submit", "Responses" and "Design" exist in the forms terminology table. "Run Flow", "Flow Document" and "Cancel Flow" exist in no catalogue: they are composed at runtime and need a catalogue key first. The sibling forms matrix session was told how to author against the new API.
- Product UI texts live in 51 code-first Rust terminology tables. The `rust-terminology` reader makes them journey-readable as they are; turning them schema-first (JSON catalogues compiled into Rust) is a separate, larger refactor.

## Follow-up (11/28 evening): dev servers that cannot go stale

Requested by the fleet coordinator (wave-1127 worker feedback item 14). The change was staged rather than edited live. The handover is `wave-1127/result-serve-claim.md` in ticket 26/11/13 FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION, which names the stage `SP/serve-claim/stage`.

- **Holder identity:** the lease now records `holder {pid, startMs}` and is judged by `processHolderAliveV1` (`🏃️process/🔖️identity`, the rule the fleet's reservation reclaim uses). A dead holder or a reused pid frees the lease.
- **Exclusive port claim:** a machine-wide `🔌️ports/<port>.json` is created whole or not at all (hard link). A requested port that a live holder already claims is refused, naming that holder in en/de. A port bound by a process that holds no claim is refused and leaves no claim behind. A dead holder's claim is reclaimed. ServeScript reserves the port before taking the lease and releases both.
- **Served-build record:** the instance receipt, summarised by `servedBuildV1` (components with their source digests, plus one SHA-256 over all of them). Staging also restages when only the source digest changed.
- **Probe:** `probeServeInstanceV1` returns one of `absent`, `holder-dead`, `starting`, `port-unclaimed`, `unrecorded`, `stale` or `trusted`. `journeys` runs only against a `trusted` instance.
- **Proof:** the instance tests passed on worker g1-m10 inside the land overlay. The typecheck was not proven: it was stopped at the 3072 MB test-file ceiling and is left to the train's gate.
