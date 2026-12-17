# 🩺 Tooling Health Audit (2026-12-10)

Read-only audit of the repo tooling for the Puzzle plugin end-to-end effort. Nothing was deleted, edited, built, or passed to ticket tools. No `repo dashboard`, no `pkill`, no modifying git commands.

## 1. Binary age vs. sources

- `/home/deck/.local/bin/repo` is dated 2026-12-07 19:20 (208 MB bun-compiled launcher).
- `repo --version`: `repo launcher 1.1.0 (contract 1)`, runtime bun 1.4.2 ready, `implementation 0.1.0 (🧰️framework/🛍️products/🦑️repo/package.json)`.
- Newest file under `🦑️repo/` and `🧰️framework/🛍️products/🦑️repo/` is 2026-12-09 00:24 (about 29 h newer than the launcher).
- The implementation is loaded from sources, so source edits take effect without rebuilding the launcher. The launcher itself is only stale if its embedded launcher code changed after 12-07.

## 2. Command results (SEMIO_LANGUAGE=en)

| Command | Result |
|---|---|
| `repo show projects` | Refused, exit 1: `graph: the native read of the sealed generation was refused (the graph store is held by another process and did not release in time); this query has no other reader and stops without an answer. Retry when the host is calm, or seal a generation with repo graph --graph-policy=fresh` |
| `repo show project <puzzle>` | Refused, exit 1 (tried with `puzzle` and `🧩️puzzle`). Capacity refusal: `show needs at least 2304 MB, but the enclosing command project holds 10496–11612 MB of this machine and itself waits for this command ... Start the outer command with at least 2304 MB (for example repo capacity run --memory=2304)`. The run also restarted on the current implementation and hit the same `ownershipWalkCheckpointedV1` export failure described below. |
| `repo capacity status` | Works. 9662 MB available of 15848 MB, pressure normal, swap 1619 MB, load 6.86, 5 running, 0 waiting. Guard calm. Last warden cancel 17606 s ago (about 4.9 h), of pid 1549107 (9351 MB). Broker reports unit waits "although nothing runs" (grant 1838 MB, budget 236 MB). |
| `repo fleet status` | Works, partially. 1 running, 1 alert, 9 warnings. Alert: implementation snapshot `⌨️command/📦️dependencies` blocked by `SyntaxError: Export named 'ownershipWalkCheckpointedV1' not found in module ...🕓️walk/🟦️.ts`. 8 of 16 sources failed (fleet store not mounted). Caches 0.5 GiB over machine budget. Host store 23.9 of 120.5 GiB. |
| `repo doctor` (read-only) | Works. `degraded: work runs, but something slows it`, 0 errors, 6 warnings, 7 notes. Warnings: docker tool not installed; 13 hold-and-wait lock order violations; no published graph generation; scopes `♻️mit-bestand`, `🌎️hub`, `🏢️semio-tech` changed after their generation. Notes: 7 out-of-order lock violations; stale lease rows; 2 dead agent sessions; 7 undeclared cache entries; capacity/replica/typecheck probes empty. |
| `repo cargo --help` | Works (usage only, nothing run). |

Not re-run in this audit (only the earlier reports are noted): `repo cargo` / `repo test-file` "ingress unavailable" or stale Cargo request contract, and `repo clean` crash "Original parent Script process invocation required". Live evidence: a `cargo test --offline --locked` process (pid 1859014) is running under the toolchain in `.cache/b/t/m/r/...`, so the cargo path is active.

Summary of what works: launcher and runtime, capacity status, fleet status (read), doctor (read), show-help output. Refused: show projects, show project, and anything that needs the graph store while it is held.

Items worth acting on (not done here):
- Fix the missing export `ownershipWalkCheckpointedV1` in `🕓️walk/🟦️.ts` (blocks the implementation snapshot and the puzzle show path).
- `repo graph --graph-policy=fresh` once, outside a task, to publish a generation.
- `repo dependencies ensure` for the three changed scopes.
- `repo doctor --fix --only=leases` and `repo doctor --fix --only=sessions` are the documented safe repairs.
- Run `repo show project` from outside any capacity command, or with `repo capacity run --memory=2304`.

## 3. Disk, inodes, stale trees

- `/home`: 464.6 GiB total, 288 GiB used, 164 GiB free (64 %). Capacity status agrees: soft 20 GiB, hard 10 GiB, level ok.
- `/home` inodes: 5,966,400 total, 5,199,807 used, 766,593 free (88 % used). Soft watermark 238,656, hard 119,328, level ok. Inode headroom is the tighter figure to watch.
- `/home/deck/semio/.cache/s`: about 2.3 GiB (du -sh; `du -sk` on `p2` alone reports 2.7 GiB, so the number is moving). `p2` (about 2.7 GiB) and `nat` (16 KB) were written today, so they are active, not stale. All other entries are 16 KB to small, and `find -mtime +1` on the top level returned nothing. Nothing in `.cache/s` is a safe deletion target now. `.cache/s` is git-ignored (`.gitignore:504 *.[Cc]ache`).
- Ticket `🗑️generated` folders (only two exist):
  - `GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated`: 28 KB, this ticket, in use by the audit shell. Not a deletion target.
  - `PUZZLE-PLUGIN-PERFORMANCE-END-TO-END/🗑️generated` (ticket 🎆️26/🌙️12/☀️08): 2,338,756 KB (about 2.3 GiB), newest mtime today. Largest: `retained3d-1` (193 MB), `import-cursor` (153 MB), `clone2d` (153 MB), `durable` (135 MB), `heap2d` (131 MB). `lsof +D` shows no open handles. It is recently active, so it is a deletion candidate only after that ticket closes. Not deleted.
- Mirror folder `/home/deck/semio/🌎️hub/.🧬semio`: 31 GiB (31,873,896 KB), 22,866 files, 34,151 entries, top dir mtime 2026-11-28. It mirrors the ticket tree (`🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/...`). `git ls-files` returns 0 entries and `git check-ignore` does not match it, so it is untracked and not ignored. It is a stale-looking candidate (about 31 GiB, 3 weeks old) that should be confirmed with its owner before removal. Not deleted.
- Running processes using generated/cache trees: `cargo test` (pid 1859014) on the Puzzle plugin, `repo` mcp dev stack (pid 1825723, its rustc children), and fleet upload (pid 1829141) on `.cache/b/r/m/u`. Nothing in `.cache/s` or the ticket `🗑️generated` folders listed above is held open except the cargo lock files under `.cache/s/nat/debug`.

## Deletable candidates (none deleted)

| Path | Size | Status |
|---|---|---|
| `🌎️hub/.🧬semio` | 31 GiB | Untracked, not ignored, 3 weeks old. Confirm with owner. |
| `.🧬semio/.../PUZZLE-PLUGIN-PERFORMANCE-END-TO-END/🗑️generated` | 2.3 GiB | Active today. Delete after that ticket closes. |
| `.cache/s/p2` | 2.7 GiB | Written today. Not stale. |
