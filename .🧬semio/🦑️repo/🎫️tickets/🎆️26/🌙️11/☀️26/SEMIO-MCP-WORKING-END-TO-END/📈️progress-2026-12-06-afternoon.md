# 📈️ Progress Report (2026-12-06 15:55)

Follows [📈️progress-2026-12-06-morning.md](📈️progress-2026-12-06-morning.md).

## Starting point (14:46)

Both project MCP servers (`repo`, `semio`) timed out at connect (30 s) in Claude Code.

## Found and fixed

| Problem | Fix | Write-up |
| --- | --- | --- |
| The seed launcher installed at 12:41 (Rust, from current source) had no route planner, so every verb went to the build door: `repo dev mcp stdio os` → `Unknown command "dev"`, `repo mcp` → `Unknown command "mcp"`, `repo --version` → internal error | The seed plans workspace / mcp / version / build routes; fixture vectors added; reinstalled. **`semio` now answers `initialize` in 0.55 s with the exact `.mcp.json` command** | [🔎️launcher-route-fix.md](🔎️launcher-route-fix.md) |
| The `ComputedImportSites` row of `🔌️providers/🟦️.ts` listed no roots, so the closure gate refused the computed provider require. Every component build (note, gis, stdio, stdio-text) stopped at the Cargo manifest check | The 9 designated provider modules are declared as roots. The retry still failed, so an agent is tracing the gate | [🔎️uncaptured-provider-require.md](🔎️uncaptured-provider-require.md) (in progress) |
| The flow harness could not expect JSON-RPC gateway error codes | `outcome()` reads `error.data.gatewayCode` | [🐍️probe-flow.py](🐍️probe-flow.py) |

## Fixed since 15:10

| Problem | Fix | Write-up |
| --- | --- | --- |
| The closure gate refused the computed provider require, so every component build stopped at the Cargo manifest check | The roots edit was correct. It took effect after `SEMIO_REPO_SEAL=promote repo`; every machine needs one promote after it receives the schema change. Fixture cases `declared-root-require` and `undeclared-root-require` added | [🔎️uncaptured-provider-require.md](🔎️uncaptured-provider-require.md) |
| Nested `repo` children of the server refresh refused with `pinAbsent` | `🏛️sealed/📍️establish` gives an unpinned start a pin of its own (inherited token, then digest, then own group). Fixture with 9 vectors and a Python model | [🔎️nested-partition-pin.md](🔎️nested-partition-pin.md) |
| `repo run repo-mcp:install` refused: "Closed captured runtime entry command required". The 32768-byte loader cap of the captured entry reader was below the closure policy (65536) and the loader (35249 bytes) | Reader schema aligned with the closure policy, with a fixture test. Promotion was also unblocked by `"private": true` on `@semio-tech/ui-styling`, which the provider roots pull into the closure. **`~/.local/bin/repo` is installed** | [🔎️repo-mcp-install.md](🔎️repo-mcp-install.md) |

## Connect times with the exact `.mcp.json` commands

| Server | `initialize` | `tools/list` |
| --- | --- | --- |
| `repo` | 0.11 s | 64 tools |
| `semio` | 0.73 s | 28 tools (after warm-up, 11.8 s) |

## In progress

| Item | State |
| --- | --- |
| Republish the four component models with the current tooling | note → stdio-text and gis → stdio are reading the project graph |
| Provisioning starts the live build script instead of the sealed door | Sonnet agent → [🔎️sealed-provisioning.md](🔎️sealed-provisioning.md) |
| UI tools | Need the `s` playground in a browser (`repo dev playground s react prototype`, port 6070). No headless shell exists; the closest is the Rust bridge codec test |
| Vite import refusal in `repo test-file` (`installed-dynamic` case of the closure sites fixture) | Owned by a peer who is editing `🍞️bun/🟦️.ts` |

## Verified now

[🧪️flow-framework.jsonl](🧪️flow-framework.jsonl), run through the `.mcp.json` command: 15 of 17 steps passed. The 2 UI resources answer the documented retryable `PLUGIN_UNAVAILABLE` (no shell attached); the flow now expects that. Steps covered:

- `tools/list` (28 tools), `resources/list`, `prompts/list` and `prompts/get`;
- workspace and capability resources;
- `context_resolve` (en and de), `capabilities_search` and `capabilities_describe`;
- `artifact_open` and `artifact_snapshot`, and the history resource;
- `inference_list` and `conversation_reply`.

`claude mcp list` reports both project servers as "pending approval". Approving them is the user's step.

## Since 16:30

| Problem | Fix |
| --- | --- |
| The closure loader skewed across machines after a peer changed the file transport ("Actual single evaluated immutable loader required"), and a failed door start kept its pin | The trampoline withdraws the pointers of a door that took its own pin when the door gives no start report (exit 75). Healed with one promote. Write-up: [🔎️sealed-door-loader-start.md](🔎️sealed-door-loader-start.md) |
| The workspace script `📜️script.ts` still loaded the deleted `📝️commit` inventory module, so the graph owner refused | The two stale loaders were removed (commit is native now) |
| The graph service kept an older sealed image (`firstConflictStreamV1 is not defined`) | `SEMIO_REPO_SEAL=promote repo scheduler status` (snapshot `c71703cba676`) and `repo service host stop` |
| Every component build sat an hour or more in `graph.host.plan`, looping on "publishing the sealed graph to the fleet" (`exchange-publish`: the closure graph offer runs again and again while the replicated tree changes), and two builds were killed by SIGKILL | Fallback to the local graph read: the builds run with `SEMIO_FLEET_GRAPH=off`, one after another to ease memory pressure (swap 6.5 of 7.2 GB). The fleet exchange is being built in parallel by others |

The MCP connect failure Claude Code shows is the one from 14:46. Both servers start in under a second with the exact `.mcp.json` commands. With a PATH without `~/.local/bin`, `repo mcp` resolves to the seed launcher, which refuses the command and says to install the full binary.

## Since 18:15

| Problem | Fix |
| --- | --- |
| Three graph services of lane overlays (`~/.l/3f08/s/repo-{2,3,4}`, `repo-4` already gone) had held a command stuck in `source.inventory.imports` for 65 hours and pinned about 1.8 GB of swap, so the host warden held every slice worker at the swap ceiling | Their process trees were ended (they restart on demand). Swap went from 6.6 GB to 4.8 GB |
| The optional graph headroom retirement refused `inference/selections/<digest>/oc/*.pack` with "Complete closure record index required". These packs are member-indexed (`members.jsonl`) and have no `.idx` by design. The refusal froze the graph service, so the slice worker never restarted | `pairs()` in `🧾️closures/🟦️.ts` requires an `.idx` only for a pack the member index does not vouch for (`!row.trusted`). Plain record stores (`inference/mr`, case `unindexed-pack`) still refuse. Fixture case being added: [🔎️member-indexed-pack-retirement.md](🔎️member-indexed-pack-retirement.md). Promoted; builds restarted |

## Since 19:45 (state at 21:10)

| Problem | Action |
| --- | --- |
| The optional headroom retirement still failed on debris of a killed writer: 384 packs without `.idx` that `members.jsonl` does not list, in selection `f74f…` | Every untrusted pack without `.idx` now throws `IncompleteClosureRefusalV1`, which the optional retirement turns into a skip that retains everything; strict captures still throw. Fixture: 7 scenarios pass ([🔎️member-indexed-pack-retirement.md](🔎️member-indexed-pack-retirement.md)) |
| The resident graph service hangs a plan after an earlier slice worker or plan was killed: no `[graph-sealed-selection]`, the worker stays idle | No definite root cause yet; hypotheses and the evidence to capture next time are in [🔎️resident-stale-slice-hang.md](🔎️resident-stale-slice-hang.md). Workaround: the build chain stops the service between retries |
| A fleet `ready` job (`run-many` of repo-mcp, 8 jobs, 8 GB reserved) starved the graph plan of capacity | Ended (the sidecar runs it again later) |
| Source snapshot capture stalled for 30 min while holding `main.lock` and `repo-2.lock` | Ended |
| **Blocker since about 21:00:** every new program on the image volumes below `.cache/b/*/m` hangs at exec. macOS privacy protection (TCC) guards `Documents`, and a `UserNotificationCenter` consent alert is on screen. `repo` refuses with "A program on …/.cache/b/t/m/bun/… did not start within 8 s". The semio server still answers `initialize` in 0.64 s, but `tools/list` times out because its backend cannot start | Needs the user: answer the macOS dialog, or allow moving the machine state out of `Documents` (`SEMIO_MACHINE_STATE_DIRECTORY`, a persistent change to the machine's environment) |
