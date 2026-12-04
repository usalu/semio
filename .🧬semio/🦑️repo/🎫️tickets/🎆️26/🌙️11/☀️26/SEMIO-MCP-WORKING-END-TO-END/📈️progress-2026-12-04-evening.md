# 📈️ Progress Report (2026-12-04 19:55)

Follows [📈️progress-2026-12-04-night.md](📈️progress-2026-12-04-night.md).

## Progress

| Step | State |
| --- | --- |
| MCP server start, `initialize`, `tools/list` (28 tools) | ✅ Stale component models are withheld instead of aborting staging |
| Catalog with `stdio-text` | ✅ Generation 19 succeeded (9 `stdio-text` rows) |
| Note component build | ✅ Build 37 staged the component in 81 min |
| Note flow: create, open, validate, snapshot, search, reply, workspace | ✅ Passing on build 37 |
| Note flow: `action_prepare`, undo/redo, transactions, cancel, history | ⛔️ The guest's document load stalls about 150 s, and its fault could not be decoded. Decoding and history are fixed in source; the MCP server rebuild that carries them is stuck on a grant-growth refusal (agent working) |
| Stdio component build | ⛔️ Budget and member bounds are fixed. Build 7 failed on `BUILD_SOURCE_AUTHORITY` (registry changed mid-run). Agent fixing, then build 8 |
| `artifact_create s.stdio.txt` | ⏳ After the stdio component |
| GIS build, inference, full e2e flow | ⏳ After the note and stdio flows |

## Fixed since the night report

Every row below came from running the real flow on a busy, shared 16 GB host. Each fix carries fixtures or tests unless noted.

| Problem | Fix | Write-up |
| --- | --- | --- |
| Nx installation looked up under `.cache/nx`, linked under `.nx` | One `nxInstallationPathV1(originalRoot)`; a root's own `.cache` is not a relocation | [🔎️nx-installation-path.md](🔎️nx-installation-path.md) |
| Stores resolved against the snapshot instead of the original checkout | Stores use `originalRoot`, code uses `implementationRoot` (about 12 sites) | [🔎️native-caller-original-store.md](🔎️native-caller-original-store.md) |
| Test harness hand-listed bindings and drifted; build entry bundled the audit monolith | Bindings derived from module imports; audit constants moved into discovery | same |
| Catalog runs exited 1 with no message | Bilingual last-line cause for every failed run; loader names the snapshot check that failed and re-reads | [🔎️catalog-silent-exit.md](🔎️catalog-silent-exit.md) |
| A broken `Cargo.toml` surfaced only after a 35 min graph read | Cargo manifest gate before the graph read, stamped, with a peer-settle retry | [🔎️cargo-manifest-gate.md](🔎️cargo-manifest-gate.md) |
| A module a peer added mid-run killed the graph read 3× on the same snapshot | The snapshot is refreshed and the read retried, bounded and bilingual | [🔎️snapshot-missing-module-retry.md](🔎️snapshot-missing-module-retry.md) |
| The note final was refused after 45 min; "run alone" never held the door; 20 s fleet claim | Feasible units hold the door; measured peaks; claim window from the expected local wait | [🔎️run-alone-admission.md](🔎️run-alone-admission.md) |
| The warden killed a starting graph service ("unadmitted") on a calm host | Unadmitted trees cancelled only at danger/guard-refused; the service claim is written at spawn | [🔎️warden-cancel-graph-service.md](🔎️warden-cancel-graph-service.md) |
| The broker measured less free memory than the gate and the warden | One darwin availability reduction shared by all three | [🔎️note-final-broker-wait.md](🔎️note-final-broker-wait.md) |
| A unit waited hours while its build held 6.3 GB (livelock); a variant waited on a warden guard its own build caused | A unit that fits the grant runs alone; self-caused `grant` guard no longer blocks | [🔎️broker-livelock.md](🔎️broker-livelock.md) |
| A new crate anywhere broke every build (owner registry) | Snapshot reads derive missing owner rows and publish them by compare-and-swap | [🔎️owner-registry-self-settle.md](🔎️owner-registry-self-settle.md) |
| MCP staging aborted on two stale component models | A failing model is withheld with one line; the others stage | [🔎️mcp-model-roster.md](🔎️mcp-model-roster.md) |
| Stdio component over the 1000 owner scope budget; refusal shown as an "unexpected failure" | Measured budget row (1450); typed bilingual refusal | [🔎️stdio-scope-budget.md](🔎️stdio-scope-budget.md) |
| Guest faults undecodable; history NOT_FOUND for stored notes | Canonical JSON decoding with a safe preview; history read from the stored `.spr` (not yet compiled) | [🔎️note-actions-guest.md](🔎️note-actions-guest.md) |
| "Scheduler writer queue position 1" for hours | Not starvation: holds were 3 ms. The wait is now reported after 1 s and names the holder's command | [🔎️scheduler-writer-starvation.md](🔎️scheduler-writer-starvation.md) |
| A test leaked a second rejection on cancellation | Isolated rejection test per compiler | [🔎️native-caller-original-store.md](🔎️native-caller-original-store.md) |

I also stopped a stale `run-many` that had held 6.3 GB for 2¾ h. Note builds 33–36 and stdio build 6 were restarted to pick up the admission fixes.

## Open

- **MCP server rebuild:** `encoding_rs` cannot grow its 768 MB grant ("authenticated parent rebuild capacity unavailable"). An agent is on it.
- **Stdio component:** `BUILD_SOURCE_AUTHORITY` after the registry changed mid-run. An agent is on it, then build 8.
- **Note guest:** the document load stalls about 150 s for a 536-byte note. The root cause needs the decoded fault from the rebuilt server, possibly then an 80 min note rebuild.
- **Not run:**
  - the Rust broker-refusal test;
  - the Rust scheduler fixture test;
  - the type-check of the MCP workspace tests.

## Expected finish

1. MCP server rebuild and decoded fault: 1–2 h.
2. Note load-stall fix, possibly with a note rebuild: 2–3 h.
3. Stdio build 8 and the stdio probe: 2–3 h, in parallel with 2.
4. GIS build, inference and the full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl), then wrap-up: 2–3 h.

Realistic estimate: **2026-12-05 morning**. That holds only if no new infrastructure defect blocks a multi-hour build. So far one did, about every 2 hours.

## Resource use

- **Agents.** Opus coordinates. Since the night report, 22 Sonnet agents have worked, one root cause each, with 2–4 at a time whenever their files did not overlap. No Haiku agents were used: every open item was a write-heavy root-cause fix, not a read-only audit.
- **Memory.** This is the binding limit. The 16 GB host runs at 2–7 GB available with 7–10 GB swap, and the Claude app (about 3.5 GB), the fleet worker (about 1 GB), another agent session's grants and a peer's `run-many` share it. A component final needs 5–6 GB, so only one heavy build plus one probe runs at a time. More parallel builds would only queue or swap.
- **CPU.** It is mostly idle (load 3–9 of 10 cores) because builds wait on memory, not compute.
- **Fleet.** It takes ordinary units (3–17 remote jobs at a time), but no worker slot fits a 6 GB Wasm final, so finals always run locally.
- **Disk.** Fine.

## Long-term proposals

1. **Never lose hours to a late failure.** Before every long run, cheap gates must run:
   - the manifest gate (done);
   - a per-crate `cargo check` of the affected crates;
   - schema and import closure checks.

   Then a defect surfaces in seconds rather than after a 1–2 h graph read.
2. **One memory model.** The gate, the broker, the warden, component-jobs and the fleet should share one availability function (now done for darwin) and one estimate source, the measured peak. Every wait must have a provable exit: admit, grow, offload or refuse. Never wait on a level the waiter itself causes.
3. **Snapshot means snapshot, end to end.** Registry, membership, source authority and module resolution are judged against the frozen cut. The live tree is consulted only to publish, by compare-and-swap. Peers' half-landed edits then never kill someone else's run.
4. **Hot reload of policy in long-lived processes.** Brokers, the warden and resident servers should reload admission and policy code on a digest change, as the warden already does, so fixes apply without restarting multi-hour builds.
5. **Smaller finals.** The note and stdio components (5–6 GB peak, 30k-file artifact closures) should be split, as the carving entries now record. Then they fit fleet slots, and a rebuild costs minutes instead of 80 min.
6. **Incremental component builds.** Cache staged component models by source digest, so a framework-only fix does not force an 80 min component rebuild.
7. **Agent hygiene.**
   - Agents must never delete a shared `🗑️generated` folder; this session lost two logs that way.
   - Long-running logs belong in per-agent scratch.
   - Every agent run gets an owner tag in `repo capacity status`, so stale runs can be found and stopped safely.
8. **Dedicated build host or larger fleet finals.** A single 16 GB laptop that also hosts the IDE, the fleet worker and several agents cannot run component builds and probes concurrently. One 64 GB fleet worker that accepts Wasm finals would cut the critical path several times over.
