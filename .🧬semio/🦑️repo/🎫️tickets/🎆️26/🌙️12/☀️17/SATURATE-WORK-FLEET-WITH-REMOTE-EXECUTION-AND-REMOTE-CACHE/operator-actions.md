# Operator Actions for the Work Fleet (read-only audit)

Audit run on g1-server (agent b0a33af7) at 2026-12-17. Nothing was modified; no git command that changes state was run. Store read: `/Users/Shared/semio-store/v1/origins/<origin>/` (`retired.json`, `attest.json`).

Source of the verdicts: `repo fleet why-not-ready` (exit 1), `repo fleet status --json`, the replica sources under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/`, the topology provisioning script `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh`, and the mesh schema `.../🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json`.

## 1. How retirement is recorded and lifted

**Record.** One file per origin: `<store>/v1/origins/<origin>/retired.json`, written by the replica `retire` operation (`⌨️command/🟦️.ts`, function `retire`). Fields: `by`, `hlc`, `wallMs`, `reason`, `retired` (true/false), `probation.untilMs`, and `autoLift: true` unless `retire --stay` was used. Every write is also appended to `retired.audit.jsonl` in the same folder.

**Who wrote them (from the store):**

| Origin | Retired by | Reason recorded | autoLift | Time (UTC, from hlc) |
|---|---|---|---|---|
| g1-m01 | g1-m07 | probation breach: put of `exec-release-command.ts` differs from head; "stays retired until a person or the coordinator lifts it" | absent | 2026-12-16 |
| g1-m04 | g1-server | stale-base-write (old publisher code, snapshot-jumped half-applied tree); "Undo: bun sw-retire.ts g1-m04 undo" | absent | 2026-12-12 |
| g1-m05 | g1-server | same stale-base-write | absent | 2026-12-11 |
| g1-m06 | g1-server | same stale-base-write | absent | 2026-12-12 |
| g1-m08 | g1-m03 | probation breach: put of `checkpoint-and-work-contract/🦀️.rs` differs from head | absent (reason text claims "lifted by the fleet", the record does not) | 2026-12-17 |
| g1-m10 | g1-m03 | probation breach: put of `draw/.../Cargo.lock` differs from head | **true** | 2026-12-17 |
| g1-m11 | g1-m16 | probation breach: put of `writer/.../Cargo.lock` differs from head | absent | 2026-12-17 |
| g1-m13 | g1-m17 | probation breach: put of `hub/Cargo.lock` differs from head | absent | 2026-12-17 |
| g1-m18 | g1-server | stale-base-write | absent | 2026-12-11 |
| g1-m19 | g1-server | stale-base-write | absent | 2026-12-12 |
| g1-m12, g1-m16 | g1-server | none: `retired:false`, probation already expired (g1-m12 window ended 2026-12-14, g1-m16 window ended 2026-12-17) | - | not retired |
| g1-m09 | - | no `retired.json`, never enrolled | - | - |

**Two lift mechanisms:**

1. **Automatic** (`lift_drained`, `🏃️daemon/♻️retirement/🦀️.rs`): only for records with `autoLift: true`. The lift happens when the origin's attestation shows an empty incoming queue, `sync: true`, the publish code, and a `daemonDigest` that matches the lifting machine's head, and when its activity is not stalled. The lift writes `retired:false` plus a 'probation' window. Currently only g1-m10 is eligible, and it is blocked: its `daemonDigest` does not match the head yet (`attest.json`).
2. **By hand**: `retire <origin> --undo` (replica command, `⌨️command/🟦️.ts` function `retire`). It writes `retired:false` with probation and is not gated by the "origin is alive" check. It needs the replica store reachable, so it runs on g1-server, which holds `/Users/Shared/semio-store`. The fleet lifts nothing else for records without `autoLift`.

**Caveats:**
- Probation-breach records without `autoLift` (g1-m01, g1-m08, g1-m11, g1-m13) are, by design, lifted by a person. Before undo, inspect the diverging put named in the reason; undo re-admits the origin and the fleet then rebaselines its tree.
- Stale-base records (g1-m04/05/06/18/19): the reason says the origin stays paused until it runs the stale-base guard (publish level 2). Check `publishCode` in `attest.json` is >= 2 before undo. Observed: m04, m05, m18 publishCode 3 (ok); m06 has none, m19 is 8.8 days stale.
- The `sw-retire.ts` helper named in those reasons is a scratch script in ticket `CLEAR-WORKFLEET-BLOCKERS` (and `GET-STAFFAGE-RUNNING-...`). It is not the canonical path; use `retire --undo`.
- `retire` is not listed under `repo fleet` in this checkout, and the mesh verb set has no retire verb, so the lift cannot be issued through `repo fleet mesh call`. It must be run on g1-server with the store.
- I did not verify the launcher name for the replica command in this checkout. Confirm with `⌨️command/🟦️.ts` usage before typing it.

**Can g1-server lift retirement with the operator account?** Yes, for all retired origins, by running `retire <origin> --undo` against the local store, after the checks above. This is a remote-fixable step. It does not fix liveness or hostname problems.

## 2. Enrolment and restart-mesh

- **Enrol** (g1-m09, g1-m19 `not-in-roster`): `🗺️topology/🥾️provision/🐚️.sh` is a sudo script that runs on the machine itself. It writes system settings (fstab/LaunchDaemons, sysctl, services), so it cannot be run from g1-server. Re-running is safe when `.cache/f/machine.json` already matches the origin and group.
- **restart-mesh** (mesh causes `stale-entry`, `sshd-off`, `sshd-wedged`, `address-stale`): the fix label is `restart-mesh`, but the closed mesh verb set (`ping, status, stopped, resume, restart-replica, rebaseline, sync-on, sync-off, adopt, collect, reap, end-orphans, log`) has no mesh-restart verb. `restart-replica` restarts the replica, not the mesh. So a mesh restart needs local action on that machine. A remote `restart-replica` is worth trying where the peer is reachable.

## 3. Per-worker classification

Legend: (a) fixable remotely by an agent or the operator from g1-server. (b) needs the human at the keyboard or power of that machine.

| Worker | State (why-not-ready / status) | Cause (evidence) | Remote-fixable? | Action |
|---|---|---|---|---|
| g1-m01 | retired (g1-m07 probation breach) | put of `exec-release-command.ts` differs from head; no auto lift; readiness silent 11.5 h; daemon SIGTERM refused; attest fresh (8 s) | (a) lift after review; (b) liveness if still silent | Review put, then `retire g1-m01 --undo` on g1-server; if silent persists, (b) |
| g1-m04 | retired (g1-server stale-base) | publishCode 3, attest 1 s, status "working" fresh | (a) yes | `retire g1-m04 --undo` on g1-server |
| g1-m05 | retired (g1-server stale-base) | attest 1 s fresh, incoming 3, readiness silent 16 h | (a) lift; readiness (a) try `restart-replica`, else (b) | `retire g1-m05 --undo`; then `repo fleet mesh call g1-m05 restart-replica` from g1-server |
| g1-m06 | retired (g1-server stale-base) | mesh status call exit 255; attest 1031 s old, incoming 92457, publishCode none; loop-failed | (a) try restart-replica; (b) if unreachable | `repo fleet mesh call g1-m06 restart-replica`; else (b) |
| g1-m08 | retired (g1-m03 probation breach, no autoLift); status working | disk 11.0 GiB free of 228 GiB; mesh stale-entry | (a) undo and collect; (b) mesh restart | `retire g1-m08 --undo`; `repo fleet collect g1-m08 --what=cache-images,ticket-output`; (b) restart mesh |
| g1-m09 | never enrolled, absent | no readiness record, no mesh entry | (b) | Enrol at keyboard (block B) |
| g1-m10 | retired, autoLift true (g1-m03 breach) | auto lift pending; daemonDigest does not match head yet; working dependencies 3/5 | (a) wait for auto lift, or undo | None needed now; check again later |
| g1-m11 | retired (g1-m16 breach, no autoLift) | Cargo.lock put differs from head; working, incoming 114 | (a) review then undo | `retire g1-m11 --undo` after review |
| g1-m12 | not retired; offline 10.5 h | attest 38403 s old; replica 80938 events behind; mesh stale-entry | (b) | Power/network check, then restart mesh (block C) |
| g1-m13 | retired (g1-m17 breach, no autoLift); working | hub/Cargo.lock put differs from head | (a) review then undo | `retire g1-m13 --undo` after review |
| g1-m16 | not retired (probation expired); readiness silent | attest fresh (7 s); dependencies blocked: "Case-sensitive host filesystem required for a directory partition" | (b) | Create a case-sensitive volume (block D) |
| g1-m18 | retired (g1-server stale-base); duplicate host name | publishCode 3, attest fresh; native 1/5 | (a) undo; (b) hostname | `retire g1-m18 --undo`; block A |
| g1-m19 | retired (g1-server stale-base); not in roster; offline | attest 761458 s old (8.8 d); compile error in semio-framework-repo-cli; duplicate host name | (b) enrol and hostname; (a) undo only once back | Block B and A on the machine |
| g1-m03 | ready; duplicate host name carrier | hostname uelis-mac-mini-2 | (b) | Block A |
| g1-m07 | working, native promotion failed (memory reservation); duplicate host name | fleet fault and hostname | (a) retry; (b) hostname | Block A |
| g1-m20 | working, repo-mcp 2/5; duplicate host name | lease database required; hostname | (b) hostname | Block A |
| g1-m14 | working dependencies 3/5; swap 4.7 GB | memory pressure; "image-host-free-insufficient" | (a) fleet collect; (b) if disk | `repo fleet collect g1-m14 --what=cache-images` |
| g1-m15, g1-m17 | working native 1/5 | lease database; repository registry handoff refused | (a) retry via fleet | None (no human) |
| g1-server | no readiness record | this host | (a) diagnose locally | `repo fleet status --section workers` on this host |

Liveness-only workers (no retirement): g1-m02 ready (no action). Note: g1-m01, g1-m05, g1-m06, g1-m16 have fresh attestations, so the replica is probably running and only the readiness record is stale; check on the machine before assuming it is down.

## 4. Ready-to-paste blocks for the human

Run each block on the named machine, in the Terminal of the logged-in user. Commands use `repo` as required.

**Block A: duplicate host name (g1-m03, g1-m07, g1-m18, g1-m19, g1-m20)**
```
cd "$HOME/Documents/semio"
repo fleet hostname apply
```
Answer `yes` at the prompt (it asks for sudo). Refused without a terminal; nothing to do when the name is already right.

**Block B: enrol (g1-m09, and g1-m19 re-run)** (macOS/Linux; Windows uses `🔵️.ps1` in the same folder)
```
cd "$HOME/Documents/semio"
sudo bash "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh" g1 g1-m09 --user "$(whoami)" --plan
sudo bash "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🐚️.sh" g1 g1-m09 --user "$(whoami)"
```
For g1-m19 replace `g1-m09` with `g1-m19`. After it finishes, if exit code is 3 (native build pending), run it again later. For g1-m19 also run `repo run repo-mcp:install` to fix the stale repo binary reported in its compile error (not verified as the right fix).

**Block C: silent or offline machines (g1-m01, g1-m05, g1-m06, g1-m12, g1-m16, g1-m19)**
1. Check power and sleep: `pmset -g` (macOS) and confirm the machine is awake and on the network.
2. Check the local view: `repo fleet mesh reach`.
3. Check Remote Login is on (macOS: System Settings > General > Sharing > Remote Login). This is a security setting; the human enables it.
4. Restart the account's replica service (the LaunchAgent of the replica; label not verified here), or log out and back in. A reboot is the safe fallback.
5. Report back `repo fleet mesh reach` output.

**Block D: g1-m16 case-sensitive volume**
The directory partition requires a case-sensitive host filesystem. The human creates a case-sensitive APFS volume (Disk Utility) and re-runs Block B for g1-m16 with the volume mounted at the worktree path. Not verified as the only path.

**Block E: g1-server readiness record**
Run on this host: `repo fleet status --section workers` and report the output.

## 5. How to lift retirement (summary)

1. Read the record: `python3 -c "import json;print(json.load(open('/Users/Shared/semio-store/v1/origins/<origin>/retired.json')))"`.
2. Inspect the reason (for probation breaches, the diverging put; for stale-base, publishCode >= 2 in `attest.json`).
3. Undo, on g1-server, with the store reachable: `retire <origin> --undo` (replica command). Confirm the launcher first.
4. Verify: `repo fleet why-not-ready <origin>` shows no `retired` blocker.

## Method notes

- Read-only. No source file, record or git state was modified.
- I briefly started a broad `find /` search by mistake; it was stopped at once and had no effect.
- Live mesh probes (`repo fleet mesh call ... ping`) were not run, to keep the audit read-only; the g1-m06 failure is taken from the why-not-ready report.
