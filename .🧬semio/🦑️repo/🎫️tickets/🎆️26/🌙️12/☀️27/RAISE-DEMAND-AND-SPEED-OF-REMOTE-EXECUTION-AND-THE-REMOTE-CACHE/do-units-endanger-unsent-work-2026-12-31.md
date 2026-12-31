# Do remote compile units endanger unsent work? (31 December 2026, about 04:50)

Read only, on the hub. No machine called, no mark, job or process touched. **[C]** read in code, **[L]** measured in a log or record, **[N]** read in a ticket note (someone else's reading), **[I]** inferred. Line numbers are of live code on the hub; a worker runs the code of its own checkout (see 5).

Paths: `RE` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`, `SW` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`, `HC` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`.

## Verdict

**Not shown unconditionally.** A sandboxed unit does not write outside its own folder below `.cache` and needs no restart. But "harmless" does not follow: a unit adds memory, CPU and disk load, and on these machines load and low disk set off things that do touch the sync or files (watchdogs, peers' restart/reset orders, peers' disk clean-up). Under the limits below the risk is small for ONE unit at a time on g1-m17. It cannot be proven from the hub that no unsent file changed.

## 1. What is written

| What | Where | Evidence |
|---|---|---|
| Private input root, scratch, `TMPDIR`, job-token fifo | `<home>/work/<worker>/<random>/r`, removed after the unit | [C] `RE/👷️worker/🟦️.ts:443,538,652,748`; `🧵️codegen` |
| Input blobs | `<home>/blobs`, temp then rename, pruned | [C] worker `:184-213,218-290` |
| `<home>` | area `remote-execution-worker`, partition `dependencies` (`.cache/b/d`), budget 5.5 GiB | [C] `RE/🛰️sidecar/👷️agent/🟦️.ts:190-195`; ledger `🔣️policy.json:1662-1669` |
| Machine content store | read only | [C] worker `:208-209` |
| Results, logs | sent to the hub's store over HTTP; report to the scheduler | [C] worker `:620-640,780-800` |
| Grants, waiters | `~/Library/Caches/semio/host-capacity` (outside the checkout) | [C] `HC/🎫️gate/🗂️directory/🟦️.ts:9-13` |

Nothing inside the replicated tree outside `.cache` (`.gitignore:334`). Without a mounted partition the writes go to a plain folder, still below `.cache` [N, `a-worker-refuses-without-its-partition`]; now not mounted on m02, m06, m11, m20 [L `partitions.json`].

**Sandbox** [C `RE/🔒️sandbox/🟦️.ts:34-44`]: `(allow default)`, then no network, no file writes except the input root, `/dev` and `utmpx`; no reading of file contents under `/Users` and `/Volumes` except the root. So a unit can neither write nor read the live tree. The carried-source macro leak concerns `cargo carried`, not units.
Not denied: **signals to other processes**, `launchctl`, mach calls [C `(allow default)`]. A proc macro that ends processes is not stopped [I, hostile or broken code only].

**Sandbox missing:** `auto` falls back to `isolated-root` without a word of refusal: confinement `none`, rustc actions still run, because the policy is `best-effort` and only `actions=any` is refused [C `🔒️sandbox:111-119`, worker `:709-713`, `RE/../🔣️policy.json` worker `confinement`]. The probe has a 10 s timeout [C `🔒️sandbox:79-81,87`], so **a very loaded Mac at agent start can lose its sandbox** [I]. Unconfined, the arguments are still validated (`🧱️actions/🟦️.ts:94ff`), but proc macros could write anywhere. The hub can see it: registration says `confinement: full` or not.
Also: the input-link check is lexical [C `🔒️sandbox:66-70`] and the unsandboxed worker creates folders through those links; a chain of links could lead out [I, needs a hostile requester; not tried].

**Not only compile units come with "open":** checkout tests run outside the sandbox [C worker `:576`]; class marks and `open.<class>.<machine>` rows decide. No such row exists for any unsent machine now [L drain file].

## 2. Can a unit end or restart the sync?

| Path | Limits that exist | Assessment |
|---|---|---|
| Warden kills for memory | Replica and fleet entry are never subjects [C `HC/🛡️warden/🧬️schema/🔣️.json:576-584`; the native daemon's path contains `/semio/fleet/entry/`, seen on the hub]. Units are lent work and can be stopped over their grant [C worker `:790`] | Sync is not a victim. Other local work (builds, tests of agents) can be [I] |
| Kernel: memory exhaustion, panic, jetsam | Admission: 15 % floor, pressure warn refuses above 1,024 MB or while swapping, one unit of 6 GB or more [C `RE/🌡️load/🟦️.ts:121-170`, `🧬️schema`] | Judged at admission with the DECLARED peak; no protection of the sync beyond it [I]. A panic on 6 December is recorded in the warden law [C comment] |
| CPU starvation | Refuses new units at load 1.5 per core; concurrency = cores; linked units up to 8 threads; running units are not stopped for load [C `🌡️load:111`, policy]. Sync runs at class `interactive`, the agent `standard` [C `🛰️sidecar/🪜️priority/🧬️schema`] | The boot supervisor SIGKILLs after 300 s without a completed turn, 120 s blocked loop, 30 s silent beat [C `SW/🔁️replica/🛟️supervisor/🟦️.ts:164,553-556`]; the daemon exits 75 after 20 min apply stall [C `🏃️daemon/🦀️.rs:262-270`]. m21 had a 366 s round without restart [N], so the installed program counts differently: not understood |
| Turn longer than 120 s ("resumed (gap)") | none in the worker | After a gap the stamp rules apply again: a local file differing and older than the apply is held, its bytes go to `lost/` [N `SW/README.md` "Bursts of old content"; N gap measured 76/76 turns above 120 s]. **Long turns, not only restarts, change how local files are judged** |
| Peers' healers | restart if attestation stale 20 min; restart then **rebaseline** if health stale 10 min [C `SW/🔁️replica/🧷️sidecars/🚑️healer/🟨️.mjs:116-123`, schema] | **Live on these machines** [L `fleet/heal/audit`]: m06 restarted 11.6 h ago, m08 restarted 42 h and reset 76 h ago, m22 reset 50 h ago. A machine made slow by units is what they act on [I] |
| Disk full / low | Worker takes no unit only below 3 GiB host + 0.5 GiB per action [C policy `disk`, `🛰️agent/💽️disk:27-31`] | Far too low to protect anything. Below **24 GiB** peers order `collect` [C healer `:127`, floor 25,769,803,776]: m02, m06, m11, m20 received 42 to 48 starts in 48 h [L]. It deletes old `lost` copies found in a journal, `.cache/f/runs`, `tmp`, ignored build outputs and large ticket `🗑️generated` files [N `mesh-42-and-unsent-work`]. Never-sent tracked edits are not touched; ignored files are the only copy. Units grow the sparse image, up to about 5.5 GiB, and it does not give the space back by itself [I] |
| Role restarts, landing | Sidecar roles restart on code change without the sync [C `🛰️sidecar`] | Units cause no landing. The sync restarts itself for new code after a self-check [C `🏃️daemon/🛟️supervise/🦀️.rs:325`]; the unsealed machines and m08 show a pending code adoption [L `attest.pending`], independent of units |

## 3. What a restart or reboot does to unsent files

- Files stay on disk. The daemon starts again (LaunchAgent; after a reboot only with a logged-in account) [N `SW/README.md`].
- **Sending machine (m03, m08):** edits newer than the fleet's head go out. After a gap or resume, a differing file older than the apply is held, bytes in `lost/` [N README]. With a reset marker, files written before it that differ are moved to `lost/<hlc>/` and **set back to the fleet's text** [N README "Existing repository"; C verdict `SW/🎣️tiers/🦀️.rs:682-686`]: a never-sent file older than the head is replaced, the copy stays only on that machine [N `sync-program-decision-2026-12-30`].
- **Receive-only ("unsealed": m02, m06, m11, m17, m20, m22)** [L `attest.publishGround`]: they publish nothing. The feared case is a restart that reads the seal and then sends days-old texts over newer ones [N `receive-only-2026-12-30`, `report-2026-12-30:71`]. The installed program asks for the seal once per start; the newer source re-asks every 60 s [C `🏃️daemon/🦀️.rs:106-135,253`; N]. Counter-observation: **m06 was restarted 11.6 h ago and is still unsealed** [L], so a restart does not necessarily unseal.
- Why the rule exists: those two harms (old text published over newer; never-sent file set aside silently), plus a watchdog that had hit every one of those machines under load [N report:71].
- Already true without any unit: incoming changes overwrite local edits (last writer wins, copy in `lost/`); `conflicts.json` shows m02 and m08 as loser once each in the last 48 h [L].

## 4. Units and sending

- **Unsealed machines: no effect.** They send nothing, with or without units; their journals are unchanged for 51 to 240 h [L `segments`].
- **m18 log** (`rce-logs/20261231/open-m18.log`), sync rounds: 03:24 to 04:14, 2 to 126 units, window medians 41 to 55 s, max 114 s (the max before the units). 04:40 to 04:50: median 80 to 81 s, max 160 s, but the round was already 81 s at opening, before any job. No slowdown attributable to units; no controlled comparison. Earlier: 115 s open against 112 s closed [N `marks-evidence`].
- **m03, m08 (sending, unsent as queued):** turns are now 205 s and 62 s [L `activity`]. Load would delay sending [I, not measured].
- Apply is held on short disk (`disk-short`, [C `🏃️daemon:354`]); m02, m20 have thousands of such counts [L `attest.failures`].

## 5. The machines differ

| | disk free GiB | available / swap GB | `d` mounted | sync started, h ago | healer acted on sync (110 h) | ground |
|---|---|---|---|---|---|---|
| m02 | 12.5 | 5.0 / 1.0 | no | 163 | no | unsealed |
| m03 | 3.3 | 4.5 / 3.4 | not reported | 26 | no | ok |
| m06 | 9.7 | 6.5 / 2.7 | no | 11.5 | 4 restarts | unsealed |
| m08 | 41.3 | 4.1 / 0.9 | yes | 42.5 | reset, 2 restarts | ok; no publication for 259 h |
| m11 | 26.4 | 5.1 / **10.7** | no | 56 | no | unsealed |
| m17 | 36.2 | 8.6 / 0.8 | yes | 129 | no | unsealed |
| m20 | 12.0 | 8.1 / 1.1 | no | 96 | no | unsealed |
| m22 | 31.5 | 7.7 / 0.9 | yes | 50 | reset | unsealed |

[L `host/memory/partitions/activity/attest.json`, heal audit, about 04:50.] Each runs its own agent code (7 different digests) [L `sidecar-code.json`]; m08 has unsent edits in the agent role, the need model and the remote-operation worker [L `m08-unsent.sqlite`, list of 30th], so **the reading above does not cover m08**. The lists of m02, m11, m17, m20, m22 show no unsent edit of the unit worker, sandbox, load or agent files.

## Trial proposal: g1-m17

Why: most disk (36 GiB, 6 above collect floor plus cache budget) and memory, swap 0.8, partition mounted, sync untouched for 129 h although pinned jobs ran there [N coordination, m17 proposal], receive-only (no sending to slow), no healer restart or reset, watched by the running `unsealed-guard.py` (sends `sync-off` at the first journal entry). Against: more is at stake than on m20 or m22 (871 of 1,545 files missing on live, plus 527 files above 1 MB with no copy [N receive-only]). If the smallest stake counts more: m22 (331 files), but it was reset by a healer 50 h ago and has less disk.

How: ONE compile unit at a time of at most 1,024 MB, through `one-job-past-a-mark.py` (`SYNC_STARTED` = its `activity.startedMs`, mark back as soon as the job runs). Not `drain clear`: no `small` mark is live, so an open mark means up to one unit per core of any size. A single `rustc` unit, not `cargo carried`. First 1, then 5 one after another.

Open only if all hold for 30 min, stop (mark back, cancel the job) if one breaks:

| Limit | Open | Stop |
|---|---|---|
| Free disk (`memory.host.swapVolumeFreeMegabytes`) | >= 33 GiB | < 30 GiB |
| Available memory / swap | >= 5 GB / <= 2 GB | < 3 GB / > 3 GB |
| Guard level | calm | not calm for 30 s |
| `activity.turnMs` | < 30 s | > 90 s (below the 120 s gap) |
| Age of `activity.wallMs`, `attest.wallMs` | < 60 s | > 180 s (healer acts at 600 to 1200 s) |
| `activity.startedMs` | noted | any change |
| Registration confinement | `full` | anything else |
| `publishGround`; journal segments | `unsealed`; sizes noted | any change |
| Heal audit rows for g1-m17 | none running | any restart, rebaseline, sync-on, collect |

The watcher `open-for-units.py` does not check swap, confinement, the journal or the heal audit; `one-job-past-a-mark.py` checks disk, memory and calm, and `SYNC_STARTED` only at the start.

Record before, after, and 1 h after (all on the hub): sizes and names of `origins/g1-m17/segments/*.jsonl`; `attest.json` (`publishGround`, `daemonDigest`, `files`, `expected`, `manifestRows`, `driftAudit.releasedTotal/restoredTotal/holding`); `activity.startedMs`; all `conflicts.json` entries with `loserOrigin=g1-m17` (now none since 138 h); heal audit rows; `partitions.json` files and bytes of each `root/*`, `cache/f` (`lost` lives there); free disk; job id, peak, confinement. Compare changes against what the sync applied; folder counts move with incoming work.

**What this cannot show:** the hub has no hashes of m17's files now. It has the copy of 30 December 06:58 (`m17-unsent.sqlite`, path, sha256, mtime). The only real proof is one hash-only look (mesh `read`, path list of that copy) before and after. That is a question to the machine, needs the coordinator's yes, and was not done here; whether the installed gate offers hash-only answers is not known.

## Unproven

- Which sync and worker code m17 really runs against what was read; the installed watchdog's counting (the 366 s round).
- That units cannot push a turn above 120 s or an attestation stale on a machine with unsent work (no controlled measurement).
- Sandbox in force on the drained machines today (registration not read here; "full" is from the m17 note).
- Whether a restart would unseal m17.
- Contents of unsent files before and after: not visible from the hub.
- Link-chain escape and signals from proc macros: not tried.
- Live mesh version on the workers, so what `collect` really deletes there.
