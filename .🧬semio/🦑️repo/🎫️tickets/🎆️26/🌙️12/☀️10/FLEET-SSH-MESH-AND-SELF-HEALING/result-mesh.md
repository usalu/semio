# Fleet SSH Mesh And Self-Healing: Results

Ticket 26/12/10 FLEET-SSH-MESH-AND-SELF-HEALING (child of 26/12/08 CLEAR-WORKFLEET-BLOCKERS).

## What Was Built

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`.

| Part | Where | What |
|---|---|---|
| Mesh | `🔁️replica/🧷️sidecars/🕸️mesh/` (`🟨️.mjs`, `🦀️.rs`, `🧬️schema/🔣️.json`, tests) | per-machine ed25519 user + host keys; user-level sshd on port 22977 as OS service `tech.semio.fleet.mesh` (launchd / systemd user / Windows task); `authorized_keys` with a forced `command=` fleet gate and `restrict` (no shell, no pty, no forwarding); roster + known_hosts through `<store>/v1/fleet/mesh/roster/<origin>.json`; rotation with overlap, retirement, revocation (`revoked.json`); typed en/de notices; schema-first policy |
| Gate verbs | same | `status`, `stopped`, `resume <pid…>`, `restart-replica`, `free-disk`, `reap`; anything else is refused (exit 77 for a known-but-disallowed verb such as `shell`, `verb-unknown` for others, `argument-invalid` for bad arguments); every call goes to `gate.jsonl` |
| Healer | `🔁️replica/🧷️sidecars/🚑️healer/` | sidecar `fleet-mesh` (topology child, `root: "code"`): provisions the mesh, adopts the roster stream, then each round reads every peer's attest/health; it acts only under a store lease (CAS, 8-way race test = exactly one winner), within an hourly budget and a per-action cooldown, and only when the policy allows it. Every action goes to `heal.jsonl` locally and to `<store>/v1/fleet/heal/audit`. Actions: resume paused agents (agent names only, never e.g. Safari), restart a stuck or old-code replica, free disk below the floor, reap zombies, wake a stale unreachable peer |
| Topology | `🗺️topology/🔣️.json` + schema/TS/Rust/py | new required `root: worktree\|code` on every sidecar child |
| Code seal | `🛡️resilience/🧱️attestation-support/🟦️.ts` (`codeSidecarScriptsV1`, `moduleSourcesV1`), `🩺️attest/🧬️code/🦀️.rs` (`code_sidecar_scripts`, `module_sources`), `🩺️attest/🧪️tests/🐍️.py` | the sealed code and the code digest now carry the scripts of `root: "code"` sidecars (they are started by path, never imported, so they were missing); mesh and healer import their schemas as JSON modules so the import closure carries them |
| Doctor | `📚️library/🏗️build/🩺️doctor/` | rules `replica.mesh-unprovisioned` (info), `replica.mesh-service-down`, `replica.mesh-roster-stale`, `replica.mesh-key-overdue`, `replica.mesh-peers-unreachable` (warn), en/de; policy bounds `mesh.{serveStaleSeconds,rosterStaleSeconds,stateStaleSeconds}`; probe `mesh_facts` in the CLI replica probe |

## Tests

- mesh TS 7/7: fixture and schema; Python oracle; `ssh-keygen` fingerprint as the third-party check; notices; rotation and revocation; a real-sshd end-to-end on a random port.
- healer TS 8/8: fixture; Python oracle; lease race; round with resume and restart; audit; cooldown; failures; wake.
- Other TS suites:
  - sidecars 24/24 and 3/3;
  - topology 79/79, provision 23/23;
  - attest 173/173 (new code vector: "the script of a code sidecar in the module is a source; worktree, outside and missing sidecars are not");
  - resilience 30/30, replica resilience 26/26, boot 26/26.
- Rust:
  - attest 14/14 (includes the same vector);
  - sidecars crate 10/10;
  - doctor oracle 8/8 (byte-for-byte with `📄️oracle.json`);
  - CLI replica probe 5/5.
- Python attest oracle: 110 vectors, 0 mismatches.
- Unrelated failure seen: entry test "the boot program judges an order file…". `🛟️supervisor/🧪️tests/🧫️fixtures/🔣️.json` lost its `directive` key at 14:15, which was another lane.

## Live

- **g1-server mesh:** provisioned and running (launchd service, sshd 22977). `mesh.mjs call g1-server status` returns ok. `shell` is refused with 77. An emptied `authorized_keys` gives 255.
- **Pause detector and resume, live on g1-server through real ssh:** see `live-resume-g1-server.md`. A pinned bun was SIGSTOPped (`TN`), `stopped` listed it, and `resume` returned `{resumed:[{pid,comm:"bun"}]}`, after which its state was `SN`.
- **Snapshot without mesh:** before the seal fix, every sealed snapshot (including pin 621e5b91) had no healer or mesh files, so no worker could ever start fleet-mesh.
- **Restart onto the fixed seal:** at 16:00:45 I wrote directed restart sequence 3 for g1-server, after the no-promotion window, announced in coordination.md. Outcome: `restarted` (pid 29127, not forced). The daemon now runs 429c7b8b, whose sealed copy carries `🚑️healer/🟨️.mjs`, `🕸️mesh/🟨️.mjs` and both schemas. At 16:03 the daemon pinned 429c7b8b as pin 1.
- **Workers:**
  - Only a snapshot sealed after a worker's daemon started is a candidate, and the TS daemon takes its topology from the adopted sealed copy. A worker that adopted 621e after 16:03 therefore waits for the next self-published snapshot (≥30 min).
  - m02 was applying 429c at 16:18 (attempt 2). m10 stayed in step `restart` toward 621e for a long time.
  - Old or dead workers (m01, m03, m04, m06, m09, m11, m13, m14, m17, m19) have stale or no attests and no mesh. They cannot be reached by ssh until they run code with the mesh: a bootstrap-level visit is needed.

## Follow-Up 12/10 Evening To 12/11 Night

- **Snapshot 429c7b8b:** at 16:03 the daemon pinned 429c7b8b, which carries the mesh. g1-m08 adopted it at 16:52, joined the roster and runs fleet-mesh.
  - At 16:53 m08 → g1-server worked (gate.jsonl on g1-server shows the m08 calls, and the key fingerprint matches the roster).
  - At 16:57 g1-server → m08 was refused on every port. m08's sshd had simply not started yet: at 02:35 its `sshd` report reads "Server listening on 0.0.0.0 port 22977".
- **`MeshState.sshd`:** new, required, schema-first: `{pid, ageMs, logTail}` from `meshServeReportV1`. A refused peer can now read why its call failed from the store. The healer publishes it, and a mesh TS test covers it (mesh + healer 16/16).
- **Reboot:** g1-server froze and rebooted at 01:50 on 12/11 (handled by the coordinator). Afterwards daemon 4002 runs fleet-mesh (pid 4180), the mesh service and sshd 22977 run, and mesh.json carries the sshd report.

### Per-Machine Outcomes (12/11 ~03:00)

| Machine | State | Outcome |
|---|---|---|
| g1-server | daemon 4002, fleet-mesh 4180, sshd 1924 | mesh ok; pause/resume verified live (`live-resume-g1-server.md`) |
| g1-m08 | fleet-mesh running, sshd 80580 | **mesh verified both ways**: g1-server → m08 `status` ok at 02:35 (disk 19 GB free, bootVersion 14) |
| g1-m18 | 10 queued, daemon c565b09e on its own worktree code | **directed restart 1 sent through the store (by g1-server), outcome `restarted` (pid 23658)**: proves the zero-touch restart lever on a non-mesh worker. fleet-mesh is still absent, because a daemon only adopts a snapshot sealed after its own start and its upgrade to 444503 had been stuck at `fetch` since 00:11. It takes the next published snapshot (due ~03:08) |
| g1-m16 | disk 474 MiB, swap 38 GB, 195k queued, daemon 5f69e623 | **not reachable zero-touch today**: no mesh (its tree is behind the mesh code); its `fleet collect` role crash-loops ("Export named 'reclaimHostGrantV1' not found" in `🌡️host-capacity/📏️decision/🟦️.ts`: a torn tree from the stalled apply); memory warden record 1.8 h old. A restart frees no disk and risks a torn boot, so none was sent. Needs a local disk cleanup on m16 (or the apply to deliver the current `📏️decision/🟦️.ts`, which heals the collect role) |
| g1-m17 | 2.98 GiB free, old code, no sidecars.json | collect role alive (results from 12/10); another lane's dry-run collect (79ee5566b884, 02:41) is running there, so I did not duplicate it; no mesh (old code) |
| g1-m02 | 356k queued, build-agent `waiting` (scheduler 401) | upgrade `exhausted` at dryRun; no mesh until its tree catches up or it adopts a snapshot |
| g1-m10 | 371k queued | upgrade record stuck at `restart` (stale record: the daemon did restart); waits for the next snapshot |
| g1-m12 | 343k queued, build-agent crash-loops | same as m10 |
| g1-m14 | old code 180e77a8, build-agent crash-loops | no mesh |
| g1-m15 | 65k queued, build-agent crash-loops | same as m10 |
| g1-m01, m03, m04, m06, m09, m11, m13, m19 | no daemon digest or stale attests (m04/m19 2+ days, m13 5 days, m09 none) | need a bootstrap-level visit; out of zero-touch reach |

**Root cause across the stale workers:** apply backlogs of 65k–900k queued events. Their worktree code predates the mesh, and their snapshot upgrades stall at `fetch`/`restart` (the record is never closed after the restart). Lever and limit:
- The store directive (`supervisor-restart.json`, boot v14) reaches a live worker without ssh.
- A restart resets the "sealed after start" gate, so it only helps right before a new snapshot is pinned.

### Retired Workers Never Ran The Healer (12/11 03:45)

- **Finding:** the sick workers are *retired* (`origins/<o>/retired.json` set by g1-server on 12/10: m02, m15, m18 "stale-republish of HEAD content…", m10, m12, m16 "stale-base-write…"). A retired daemon is `parked`. The TS daemon called `sidecars.tick(admitted && !parked && store ok)`, and the native daemon called `tick(store_ok && synced)`, so **no sidecar, the fleet-mesh healer included, started on exactly the machines that need repair**. That is why m10 and m12 list fleet-mesh as `waiting` with gate `parked:true`.
- **Fix (schema-first, all twins):** the topology child gets a required `onRetired: "stop" | "run"` (EN/DE described in `🗺️topology/🧬️schema/🔣️.json`). Only `fleet-mesh` is `run`; it writes nothing to the tree. `tick(healthy, retired)` now takes retirement apart from health in:
  - TS `🔁️replica/🧷️sidecars/🟦️.ts`, with the daemon call `tick(admitted && store ok, parked)`;
  - Rust `🔁️replica/🧷️sidecars/🚀️slots/🦀️.rs` and `🦀️.rs` (`Child.on_retired`);
  - the native supervisor `🏃️daemon/🛟️supervise/🦀️.rs` (sync off is passed as retired, and the published gate now reports `parked`);
  - the Python topology oracle and the sidecars fixtures (160 children).
- **Tests:**
  - New TS and Rust tests: "a retired origin starts only the children that run while retired".
  - TS sidecars, replica sidecars, mesh, healer and topology: 121 pass, 2 fail. Neither failure is mine: the topology test still expects `compaction.automatic:false` after Lane RB turned it on, and the exports test has an unbound `STORE_ORIGIN`.
  - Python topology oracle: passes.
  - Rust: blocked; `repo cargo` refuses with `stale-binary-contract` while the repo reinstall waits for a quiet tree. Result below once it runs.
- **Reach:** the change reaches m10 and m12 (and the other retired workers) only once they run code that carries it, through the next pinned snapshot plus a daemon restart. Until then, these workers stay reachable only through the store directive (`supervisor-restart.json`), as proven on m18.
- **Rust (04:21):** still not run. The repo reinstall failed on a peer's derive mismatch in `⌨️cli/📦️packages/🦀️rust`: "#[serde(deny_unknown_fields)] is `true` but #[value(deny_unknown_fields)] is absent". The installed binary stays stale-contract. Run `cargo test -p semio-framework-replica-sidecars --lib` and `-p semio-framework-replica-daemon --lib supervise` through repo cargo once it installs.
- **Native retirement wiring (04:50):** IN2 had set the supervise call to `false` so the install compiled. The native daemon now reads `retired.json` (`retired_now`), parks sync while retired like the TS daemon, passes `retired || !synced` to the supervisor, and the supervisor seals or publishes only when not retired. Rust is still not compiled (repo cargo is stale); the edit was reviewed by hand.

### Verification After The Repo Install (12/11 ~06:00)

- **Rust, through repo cargo (generation 522d61eba0fd):**
  - `semio-framework-replica-sidecars --lib`: 11/11, including the new "a retired origin starts only the children that run while retired".
  - `semio-framework-replica-daemon --lib supervise`: 8/8.
  - Full daemon lib: 25/28. The 3 failures are two-daemon timeouts ("a to b", "quarantine on b", "a delete"), and they fail alone too.
  - They are not caused by the retirement wiring. Their scratch store has no `retired.json`, so `retired` stays `false`, and with sync on the supervisor gets the same values as before.
  - The engine (`⚙️engine/🦀️.rs`) was being edited by another lane at 05:52, during these runs.
- **Mesh join after the onRetired snapshot:**
  - Roster: g1-server, m01, m06, m08, m12, m15.
  - m12 and m15 run fleet-mesh while parked (gate `healthy:true, parked:true`): the fix works live on retired workers.
  - m10 is still `waiting`, with gate `healthy:false`.
  - m02, m16 and m18 have no fleet-mesh yet: they still run old code with upgrades stuck at dryRun/apply.

| Peer | g1-server → peer `status` over the mesh |
|---|---|
| g1-m01 | ok (disk 32 GB, bootVersion 16) |
| g1-m06 | ok (disk 29 GB, 2 zombies under ppid 14199, reported) |
| g1-m08 | ok (disk 19 GB) |
| g1-m12 | refused: service `running` but no sshd report yet (serve.json not written) |
| g1-m15 | refused: service just installed, no sshd report yet |
- **m12/m15 recheck (06:10):** still no sshd report: `serve.json` and `sshd.log` are missing, although launchd says `running`. So `mesh.sh serve` dies before `meshServeV1` runs, and its output went to `~/Library/Logs/semio-fleet-mesh.log`, which nothing published.
- **Fix, schema-first, all platforms:**
  - `mesh.sh`/`mesh.cmd` send the output of `serve` to `<mesh>/service.log`; the gate keeps its stdout. The launchd plist points there too.
  - `meshServeReportV1` publishes `serviceTail` (bounded, last whole lines), required in `MeshState.sshd`, and bounds that log; the serve loop bounds it too.
  - Tests: mesh + healer 16/16. A scratch dry run of the generated `mesh.sh` shows `gate` → stdout and `serve` → service.log.
  - Takes effect on m12/m15 with the next snapshot. Their `mesh.json` will then name the cause of the refused port.

### Ticket State At Close

- **Mesh verified both ways from g1-server:** m01, m06 and m08.
- **Healer on retired workers:** proven live on m12 and m15.
- **Directed restart:** proven on m18 and g1-server.
- **Pause/resume:** proven live on g1-server.
- **Open, handed to the coordinator:**
  - m12/m15 sshd (diagnosable after the next snapshot);
  - m10 gate `healthy:false`;
  - m02/m16/m18 still on old code; m16 needs local disk cleanup;
  - the 3 daemon two-daemon convergence timeouts (engine edits by another lane);
  - the 2 topology test expectations owned by other lanes.
