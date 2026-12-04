# 🔎️ MCP Startup Blocked by Dependency Verify

## Root cause

- `.mcp.json` starts `repo dev mcp stdio os …`. The `dev` command requires dependencies, so the root gate (`🎛️commands/🗂️registry/🥾️provision/🟦️.ts`) and, for the staged route `dev mcp stdio os`, the first staging step (`runMcpOs` in `🎛️commands/🛠️dev/🟦️.ts`, via `ensureRootDependenciesV1`) spawn `repo dependencies ensure` as a child on every start.
- That child runs source admission, the implementation closure capture and then the receipt replay (`dependencies:generation-verify:<n>`, ~106k work units, source of the progress lines seen on stderr and the `Dependencies ready after N s` line). The receipt is invalidated by any edit of the 175 closure files, which are edited constantly in this shared worktree, and even a matching receipt costs a full tree replay. Nothing was remembered between starts, so every start paid it (54 s measured by the dev, 5.5 to 7 s measured here on a warm host, 54 s under load).
- Part of an `initialize` delay is host capacity admission of the `repo` command itself (`[capacity] waiting 5s for command`, 27 s in the first measurement). That belongs to `🌡️host-capacity`, owned by another agent, and was not touched.

## Fix

1. New sealed stamp `🥾️provision/🧷️stamp/` (schema first: `🧬️schema/🔣️.json`, data `🔣️.json` with the en/de message). The key is the SHA-256 of `bun.lock`, `package.json` and every workspace manifest (about 130 small reads), the installer inputs (`bunfig.toml`, `.npmrc`, patch files), the identity (dev:ino and realpath) of `node_modules`, and the identity plus content-addressed receipt names of `.cache/b/d/m/generation`. The cost is O(manifests), independent of the 106k-entry tree.
2. `provisionRootDependenciesV1` compares the key with the sealed stamp at `.cache/b/d/m/dependency-stamp.v1.json`. A match returns at once with a localized "sealed stamp" line. A missing or mismatched stamp, or `SEMIO_DEPENDENCIES_VERIFY=full`, runs the complete `repo dependencies ensure` exactly as before, with its progress and cancellation unchanged. After a successful run the stamp is sealed (atomic temp file plus rename), only when the source part of the key did not move during the run; receipts published by the run itself are included. A failed or cancelled run never seals. A workspace the stamp cannot vouch for (glob workspaces, missing file) yields no key and always runs the full verification.
3. The stdio server needs no further change: the `dev mcp stdio os` route is already `staged`, so the warming gateway answers `initialize` before staging; with the stamp the staging step is also immediate, so the tools are announced warm.

## Tests

- `🧷️stamp/🧪️tests/🔣️.json`: language-agnostic key cases, recomputed independently by `🧪️tests/🐍️.py` with Python `hashlib` and by `🧪️tests/🟦️.ts` with `node:crypto`.
- `🧪️tests/🟦️.ts` (9 tests): key reproduction, edit/receipt/order sensitivity, observation on a temp workspace, unvouchable workspaces, seal round trip and torn file, first run seals and next runs skip (en and de), manifest edit / `full` / missing stamp rerun, sources moved / failed / cancelled never seal, bounded cost independent of tree size.
- The existing registry suite stays green (70 tests); its provisioning ports now set `stamp: undefined` to remain hermetic.

## Measurements (`🐍️time-initialize.py`, results in `🗑️generated/time-initialize-*.json`)

| Run | `initialize` reply | Dependency step during staging |
| --- | --- | --- |
| before (1st, host under memory pressure) | 27.17 s (capacity wait) | not reached |
| before (2nd, 3rd) | 0.65 s, 0.49 s | full ensure started every time |
| before (linger 70 s) | 1.38 s | `Dependencies ready after 5.5 s` (warm host, full ensure child) |
| after, no stamp yet (full verify, seals) | 0.52 s | `Dependencies ready after 7.0 s` |
| after, stamp sealed | 0.51 s | `sealed stamp`, no child process |

The 54 s of the report is the staging-time ensure, not the handshake, in the current tree: the handshake was already decoupled by the staged route and now stays at about 0.5 s; the full ensure child (5.5 s warm here, 54 s under load) is skipped on every start after the first, and no longer competes for CPU and capacity with the server. Remaining risk: the first `initialize` can still wait for host capacity admission under memory pressure (not changed here).

Not verified: Linux, Windows and the devcontainer were not run; the key uses only `node:fs` and `node:crypto`.

## Capacity wait before handshake

### Root cause

- Every root command of `📜️script.ts` (`repo dev mcp stdio os …` included) ran inside `withRootCommandCapacityV1("root:<args>", …)`, which did `await reservation.granted` before it called the body. The grant is a 768 MB `command` request. Under host memory pressure (available memory below the 2048 MB floor) the gate queues it and prints `[capacity] waiting Ns for command …`. Nothing of the server, `initialize` included, ran before the grant, so the handshake took as long as the host stayed under pressure (27 s in the first measurement; the client gives up at 30 s).
- The earlier staging fix (dependency stamp, warm gateway) cannot help: the wait happens before the route is even loaded.

### Fix

- Chosen: the server starts first and its own root grant is requested in the background (not a tiny never-deferred grant: the gate defers every non-elastic request under a hard stop, and an `essential` request is only honoured for elastic ones, so no fixed grant is truly never deferred).
- New schema-first table `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/` (`🧬️schema/🔣️.json`, data `🔣️.json` with the en/de notice, `residentServerV1`): `dev mcp stdio`, `dev hub`, `dev playground`, `dev storybook` and `os run … --watch` (flag after `--` does not count). Every long-lived interactive server command, not only MCP.
- `withRootCommandCapacityV1` takes `background`: the body runs at once, the grant keeps waiting with its usual progress lines plus one en/de notice (`[capacity] … answers first; its own capacity grant is still waiting in the background …`) when it is still pending after 1 s, and the wait or grant ends with the body. The warden does not end a tree whose pid has a request in the gate queue, so the unadmitted-root rule stays satisfied. `📜️script.ts` passes `background: residentServerV1(args)`.
- Later expensive work (builds, component loads, `withMcpBuildCapacityV1`) keeps asking the gate for its own grants, unchanged.

### Tests

`host-capacity/🛰️resident-servers/🧪️tests/🟦️.ts` (6 tests, `repo test-file`): schema closure, language-agnostic corpus `🧫️fixtures/🔣️.json` (15 argument vectors) reproduced by an independent Python implementation (`🐍️oracle/🐍️.py`), en/de notice, under simulated critical pressure (10 MB available) an in-process stdio server answers `initialize` in far less than 2 s and the waiting grant prints progress and is gone after the server ends, the same server behind the blocking grant has no reply after 1 s and prints `[capacity] waiting`, and with no pressure the resident server still holds a labelled grant of its own pid. The existing `🚪️root-command` suite stays green (2 tests).

### Measurements (`🐍️time-initialize.py`, `🗑️generated/time-initialize-capacity-after-*.json`)

| Run | `initialize` reply |
| --- | --- |
| before (host under memory pressure) | 27.17 s (`[capacity] waiting`) |
| after, run 1 (warm host, no pressure) | 0.37 s |
| after, run 2 | 0.44 s |

The real host was not under pressure during the after runs, so the pressure case is proven by the simulated-broker test, not by a real-host measurement. Linux, Windows and the devcontainer were not run (the change uses only timers and the existing gate ports).
