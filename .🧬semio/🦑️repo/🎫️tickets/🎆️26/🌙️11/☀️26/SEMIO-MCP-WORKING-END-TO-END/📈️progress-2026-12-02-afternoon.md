# 📈️ Progress Report (2026-12-02 14:30)

Follows [📈️progress-2026-12-02-night.md](📈️progress-2026-12-02-night.md).

## Progress

| Step | State |
| --- | --- |
| Discovery, catalog, `context_resolve`, `capabilities_*`, `inference_list` | ✅ |
| Note create, open, first validate, snapshot, history and workspace resources, `conversation_reply` | ✅ |
| **stdio component build** | ✅ **first success**: 1186 units, 1 component staged, 0 failures, 65 min |
| `artifact_create s.stdio.txt` | 🔧 `txt` moved to a new `stdio-text` plugin. The catalog (Nov 25) is stale because the launcher stopped staging after a failed binary build. The launcher now stages every target ([🔎️stdio-kind-not-declared.md](🔎️stdio-kind-not-declared.md)). Catalog regeneration is queued behind a graph read. |
| Note actions, export and repeated validate (guest stored-load stall) | 🔧 The fix is in the guest ([🔎️note-load-stall.md](🔎️note-load-stall.md)). Note rebuild 13 failed on the parent memory grant (6574 MiB needed, 1638 MiB granted). That fix is in progress ([🔎️component-pass-parent-grant.md](🔎️component-pass-parent-grant.md)). |
| GIS component and the `inference_*` steps | ⏳ after note |

## Fixed since the night report

| Problem | Fix | Write-up |
| --- | --- | --- |
| A Cargo profile policy recheck aborted pinned runs (exit 75) when a peer edited the schema | Pinned runs keep their loaded policy | [🔎️snapshot-live-reads.md](🔎️snapshot-live-reads.md) |
| A source file growing between admission and read was a hard refusal | Treated as a concurrent edit, with a fresh snapshot and retry | [🔎️source-read-size-drift.md](🔎️source-read-size-drift.md) |
| Native storage refused for 229 MiB with 77 GiB free; the estimate inflated to 28 GB | Median estimate per kind, image cap raised to 64 GiB, grow-and-retry | [🔎️native-storage-refused.md](🔎️native-storage-refused.md) |
| The launcher stopped staging the catalog after a failed binary build | Every target is staged | [🔎️stdio-kind-not-declared.md](🔎️stdio-kind-not-declared.md) |
| Slice memory: the memo rows | Packed rows (957 → 39 B/row), per-load witness, one registry clone | [🔎️slice-memory.md](🔎️slice-memory.md) |
| Graph test failures after the memory work | None were regressions; 5 tests fixed, 2 left to their owners | [🔎️graph-test-triage.md](🔎️graph-test-triage.md) |
| The probe truncated replies at 3500 characters and hid error messages | Limit raised to 40000 | [🐍️probe-flow.py](🐍️probe-flow.py) |

## Expected finish

1. Parent-grant fix, then note rebuild 14 (cached units): about 1–2 h.
2. Catalog regeneration with `stdio-text`, then a stdio probe. The `stdio-text` model builds on demand: about 1–2 h.
3. GIS build: about 1–2 h.
4. Note probe naming the starved axis, the axis fix, and a possible third note rebuild: about 2–3 h.
5. Full [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl) and wrap-up: about 1 h.

Realistic estimate: **2026-12-02 late evening to 2026-12-03 morning**. Each build costs 1–4 h on this host, and every build so far has met one new infrastructure defect.

## Anticipated

- More live-tree edit aborts, until `repo run` reads from a snapshot (today only `cargo`, `test-file`, `typecheck` and `test` do).
- The note load stall may need a runtime grant change.
- Another Claude session (`claude-02a8e998`) shares this host's memory and graph worker.

## Resource use

- **Agents.** Opus coordinates. 6 Sonnet agents since the night report, one root cause each. Builds run one at a time on purpose: memory (16 GB, macOS pressure "warn") and the single graph worker are the bottlenecks. A second build only gets both killed.
- **CPU.** Load 2–3 on 10 cores; it is not the bottleneck.
- **Memory.** About 3–4 GB available.
- **Disk.** 75 GiB free.
- **Fleet.** Compile offload works: up to 15 units ran on the fleet during the stdio build. The fleet store is still skipped pending the macOS network-volume consent.

## Long-term proposals

These add to the earlier reports.

1. **`repo run` on a snapshot.** Run builds against the immutable source snapshot they already capture, so live edits by 50+ machines never abort a running build. This alone would have saved about half of today's build retries.
2. **Every resource gate waits, grows or runs alone; none refuses while the host can satisfy it.** That covers the capacity grant, the parent grant, the storage image and the slice plan. Each of these refused a satisfiable build at least once.
3. **One resident graph service per fleet.** A big machine seals the graph per revision and laptops fetch it.
4. **Plugin splits update the generated catalog atomically.** Splitting a plugin, as `stdio` → `stdio` plus `stdio-text`, must regenerate the catalog, or a check must refuse a stale one.
5. **Probes and tools never truncate the error.** Keep the message, drop bulky details (for example `installedKinds`) first.
6. **Hermetic tests.** No test reads real host state such as the warden, `/var` or the live tree.
