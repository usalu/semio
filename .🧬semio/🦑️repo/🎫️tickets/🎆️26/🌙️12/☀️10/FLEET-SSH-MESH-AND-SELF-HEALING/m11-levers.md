# g1-m11 levers and g1-m06 check (2026-12-15, 21:00 to 21:40)

Result: **no store or worktree lever reaches the wedged daemon of g1-m11.** One probe lever was applied (`restart.json`); it had no effect, for the reason below. g1-m06 runs nothing; its queued order would run at its next boot stage start.

## What m11 runs (evidence)

| Item | Evidence |
|---|---|
| Daemon code 9f45a6f9 | `attest.json` `code`/`daemonDigest`. The snapshot is **not** in `<store>/v1/bootstrap/code` (pruned). Closest source: git `0aa75758822` (2026-12-11 13:12). The daemon started 2026-12-11 03:02 (`sidecars.json` role `build-agent` `startedMs` 1796954575989), so it is that era or a few hours older. All code citations below use `0aa75758822` as proxy and say so. |
| Hybrid clock stuck | `hlc` 1797176372105 = 12-13 16:39. `head.json` same. |
| Stall point | `attest.cursors["g1-m03"]` = segment 123, byte 860900. The line at that byte of `origins/g1-m03/segments/000000000123.jsonl` is a `put` carrying the key `"base":null` (written 12-13 17:34). That is protocol 3/4 data: the same skew as m04 (closed event schema, old reader). |
| Boot stage alive | `memory.json` `others`: `sh Library/Application Support/semio/fleet/entry/boot.sh run` (pid 65561, 10 processes). |
| Boot stage reads no orders | Orders written by healers: 12-15 15:47, `heal-g1-m08` 20:54 (`adopt-store`, seq 1797364485), earlier `direct-restart` rows in `fleet/heal/audit/g1-m08.jsonl`. No `supervisor-outcome.json` ever. A boot stage that reads orders publishes `restarted`, `stopping` or `refused` (`publishDirected`, entry `🟨️.mjs:96-108`, `readDirective` `133`, poll every 5 s `796-803`). Orders entered the code after the 12-09 commit (`2dab52f8517`: 0 hits for `supervisor-restart.json`; `0aa75758822`: 1). |
| `parked.json` | Written 12-15 06:51 by g1-server. The park module (`🅿️park`) does **not exist** in `0aa75758822` (`git ls-tree`), so the m11 daemon does not read it. It only matters to the publish gate of the others. |
| `retired.json` | 12-11 18:34, by g1-server. |
| Pending code | `attest.pending` 968f6cae…: `ok:false`, self-check: `Export named 'reflogEntriesV1' not found in …/🩺️attest/🟦️.ts`. The m11 worktree is half-applied (the replica module is newer than the attest module). |

## The readiness worker (what it executes, from where)

`ready.json` today: pid 27999, state `backoff`, stage `workspace` (5 of 5), attempts 6. The stage list is `READY_STAGES_V1` = `schema.definitions.Stages.const` in `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json` (`🟦️.ts:85`):

1. `native`: `repo setup` (bootstrap kind), `greenSource`.
2. `repo-mcp`: `repo run repo-mcp:install`, `installsBinary`, `greenSource`.
3. `dependencies`: `repo dependencies sync --all`.
4. `tools`: `repo tools setup all`.
5. `workspace`: `repo run-many --projects=… --targets=build`.

Findings:
- Each attempt spawns the **installed native `repo` binary** (`/Users/ueli/.local/share/semio/launcher/bin/repo`) with those arguments, in m11's own worktree. The TypeScript behind it is m11's **worktree**, not the store. The worker reads no daemon, retire, park or restart file.
- `greenSource` (`🟦️.ts:1142-1144`, `readyStageSourceEnvironmentV1`) makes stages `native` and `repo-mcp` take the newest green generation of the fleet from `<store>/v1/fleet/green/darwin-arm64` before compiling. That channel **is live**: `ready-log-repo-mcp.txt` (19:31Z) ends with generation `7b3b4a42…` installed at `~/.local/share/semio/repo/g/7b3b…/repo`, and `repo-mcp` and `dependencies` then passed. The stuck repo-mcp loop (911 attempts, `ready-timings.json`) is over. The `workspace` stage now fails with `HostCapacityRefused` (the resident service, deterministic; its log says the code or install has to change).
- What this channel delivers: a native `repo` binary. It does **not** touch the replica daemon, the boot stage or the mesh. Nothing in the five stages installs `tech.semio.fleet.mesh` (grep for `tech.semio.fleet` only hits topology provisioning, the entry boot program, the mesh schema and the replica agent heal). The mesh service is installed by the boot program refresh and by the sidecar provisioning round of the daemon, both old on m11. The commands added today (`repo fleet mesh …`, tool `openssh`) are TypeScript in the current worktree and do not exist in m11's worktree, so the new binary cannot run them there.
- The `repo` command also runs `healReplicaAgentV1` (`🚪️door/🩹️replica-agent/🟦️.ts`): it only kickstarts a **loaded but not running** `tech.semio.fleet.replica` LaunchAgent. The daemon runs, so it does nothing.
- `sidecar-code.json`: the new sidecars (agent, graph, pool, ready, spool) restarted 20:16 with the new generation; `health` is stale (pid 82395, 4.6 days). Not a channel to the replica.

## Every store file the m11 daemon (proxy `0aa75758822`) reads, and what changes behaviour

Main loop `🔁️replica/🟦️.ts` (0aa75758822) lines 3726 to 3990:

| File | Where | Effect |
|---|---|---|
| local `.cache/f/sync.json` | `syncEnabledV1` 528, `loop:switch` 3726 | **Local only.** `attest.sync` is this switch (`attester.tick({sync:syncOn…})` 3678) and m11 reports `false`. When off, the loop takes **no turn at all** (`if(!enabled){…}` 3727 skips the whole `else` branch). |
| `origins/<self>/restart.json` | `readRestartV1` (attest `437-448`), turn step `turn:restart-directive` 3738 | Fresh `nonce` → `restart=true` → daemon exits to the boot loop. **Only inside the enabled branch.** Before it acts it dry-imports the worktree supervisor entry (`🧯️dry-import`, `dryImportRefusalV1`); a failing import (m11's `reflogEntriesV1` case) is `swap-refused`, the daemon stays. |
| `origins/<self>/retired.json` | `readRetirementV1` 3737 | `retired:true` → `follow-retired` turn, no publish. `retired:false` with `probation` lifts it (how m08 recovered). Also inside the enabled branch. |
| `origins/*/segments`, `heads` | follow | Stalled at the `base` key, see above. |
| `<store>/v1/bootstrap/code` | `upgradeCandidateV1` (snapshot upgrade, `🆕️newer-code`) | Added after `0aa75758822` (`snapshotUpgradeVerdictV1`: 0 hits there, 1 at `934560b5ec9`). The m11 attest has no `capabilities` field either. Not present in this code. |
| peers' `attest.json`, `protocol.json`, `parked.json` | fleet report / publish gate | Concern what the others publish, not m11's process. |

Self-restart on code change: `attest.pending` is the check of the **worktree** code digest against the running digest. It restarts only when `pending.ok` is true. m11's worktree is broken, so `ok:false` for good, and the daemon refuses to swap. The worktree is only changed by m11's own apply, which is wedged.

Publish-lag gate: `lagCheck` (`🟦️.ts:3990`, called at the end of each loop pass) sets `blocked:publish-lag` while `pendingLocal()` (touched, hints) stays non-empty for `Publish.lagMilliseconds`. Local changes of the workstation (533 modified, 1779 untracked) cannot publish because the origin is retired, so `touched` never drains and the loop notes the block every pass (about 30 000 per second, 113 M at 20:58). It waits for **no peer state**: only for publication, which retirement forbids. Lifting the retirement would publish the stale half-applied tree (the very reason of `retired.json`); it was **not** done.

Refusals: stale-base publish refusal (the retire reason), `swap-refused` (dry import), self-check refusal of pending code (`refused.json`, 17 KB, digests of earlier refused snapshots).

Readiness stages: see above.

Why the boot loop would fix it if the daemon ever exited: boot loop order (entry `🟨️.mjs:1253`): worktree code, then sealed snapshots, then store snapshot by fresh attestations. m04 shows it: `attest.fallback` = `{guard: code-fallback, source: store, reason: "the worktree code does not start: exit 1"}`, running store code 72dcfd34 since 20:30 with `eventSource live`. m11's worktree code would fail the same way (`reflogEntriesV1`), so **one daemon exit is enough**. What is missing is a trigger that the old daemon honors.

## Lever applied (m11 only)

`<store>/v1/origins/g1-m11/restart.json`, written 21:08:51 (nonce `a8f2506c7733ef23`, `by` g1-server, closed `RestartDirective`, temp file and rename). Monitor: `🧰️scripts/m11-watch.sh`, every 30 s from 21:10 to 21:24 (about 28 samples, output deleted).

Outcome: **none**. Over the watch window attest `wallMs` advanced, `code` stayed 9f45a6f9, `refused` stayed 68 (a `swap-refused` would have raised it), `restart.json` stayed unconsumed (the daemon never wrote a handled nonce, and no outcome), `nc 192.168.178.93 22977` stayed closed, no `mesh.json` for m11. This fits the code: with `sync` off the turn body that reads `restart.json` never runs. The file stays in place: if somebody switches the local sync on, the daemon takes it once (dry import refusal or restart onto the store code), which is harmless.

## Levers rejected, with the reason

- Unretire (`retired.json` with `retired:false` and `probation`): publishes the stale tree; m11 would have to run a daemon that takes turns first.
- Delete `parked.json` by hand: bypasses the protocol-4 lift gate (`unparkV1`, `mayReturnToActiveV1`); the old daemon does not read it anyway; m11's reader would stall at the `base` line again.
- Edit m03's segment or any shared segment: shared, closed-schema, immutable log.
- Fake `protocol.json` 4: the old reader cannot read marks 3/4; it would make publishers write marks into a fleet that m11 cannot read.
- New `adopt-store` or `rebaseline` order: the boot stage on m11 reads no orders (no outcome ever); healers already rewrite them.
- Use the readiness worker as an executor: it runs fixed arguments of the native binary on m11's worktree; nothing of what it executes comes from a store path the fleet can write, except the green native binary.

## What would work (needs one action on m11)

Any one of: restart of the service `tech.semio.fleet.replica` or `boot.sh run` (the worktree code fails to start, the boot loop falls back to the store code, as on m04); `provision.sh` again; removing the local switch `.cache/f/sync.json` (`setSyncEnabledV1`, on removes the file; then `restart.json` and the retirement are read; the dry import refuses the restart, so a plain restart is still needed).

## g1-m06 (192.168.178.86)

- Files in `origins/g1-m06/` newer than 12-15 07:00: **only** `supervisor-restart.json` (20:36, written by `heal-g1-m03`, seq 1797363409, `mode adopt-store`) and its AppleDouble `._` file. `attest.json` 07:00 (14.1 h old at 21:08), `mesh.json` 06:59, `sidecars.json` 06:59, `ready.json` 07:00, `memory.json` 07:00, `activity.json` 07:00. Nothing else writes: neither daemon, sidecars, ready worker nor mesh.
- Network: ping answers (about 3 to 40 ms); ports 22, 22977, 5900, 445, 548 closed. A host that is up with every user-domain service gone is a missing user session (LaunchAgents run in the user's gui domain).
- Pending order: `supervisor-outcome.json` shows the boot stage honored seq 1797260947 on 12-14 (state `restarted`), so its boot stage reads orders. While a child runs, the boot stage polls the order file every 5 s (entry `🟨️.mjs:796-803`); on `adopt-store` it writes `adopt-store.json` and `rebaseline.json` and `directed-handled.json`, stops the daemon, exits, and the next boot cycle starts no worktree code (`🟨️.mjs:1171-1172`: the store's green code, receive-only). So **yes, it runs on the next boot stage start** (needs a login or a reboot with auto-login). If its boot program predates `mode`, it publishes `refused/shape` and the healer falls back to a plain restart (`healShapeRefusedV1`).
- Retire record: `retired.json` 12-11, same reason as m11.

## Facts that differ from the task statement

- `ready.json` is no longer at stage `repo-mcp` with 900+ attempts: it passed `repo-mcp` and `dependencies` today (green generation installed), and is at `workspace`, attempts 6.
- The sidecars of m11 were restarted at 20:16 (new generation); the old-topology roles in `sidecars.json` (`build-agent` pid 9276 since 12-11, `compile-health` backoff 20) still belong to the old daemon.
- Orders by healers keep arriving (g1-m08 at 20:54); none is read.
