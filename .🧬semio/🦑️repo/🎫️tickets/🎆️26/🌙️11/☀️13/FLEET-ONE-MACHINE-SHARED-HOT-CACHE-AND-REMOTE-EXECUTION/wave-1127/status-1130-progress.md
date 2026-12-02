# 📊 Progress Against Worker Blockers (11/30 17:15)

Since 11/29 23:30: **62 stages landed** (146 LANDED lines in total over the wave), 11 waves of worker feedback triaged. Below: each worker blocker theme, its state, and what is still open.

## Fixed and live

| Blocker (worker words) | Fix | Lane |
|---|---|---|
| Fleet store full (507), builds refused | store budget, pins released, CAS on own volume, volume-sized limits | H253 H267 H279 H324 H367 |
| Rust build cache silently off (wrapper > 2000 files) | wrapper closure 2687 → 660 files | H362 |
| Gates wait blind 600 s for a worker | measured-peak sizing, predicted wait | H355 s2 |
| Rust gate skipped plugin crates | ownership-graph detection | H351 |
| Live-red tests block every landing | baseline-aware tests gate + `repo land baseline` | H363 (3 stages) |
| Land refused chained stages | chain-aware bases | H317 |
| Concurrent edits void long builds; own lock writes | frozen input snapshots by default | H332 |
| Identical builds run twice; no priorities | single-flight + priority queue + top inheritance | H333 |
| Crate size found only at landing | 80 % warning on save + memory predictor | H340 |
| Logs inside replicated tickets; open-ticket output deleted | central run records, open-ticket protection, watermark recovery | H336 |
| Land overlays full copies (disk full) | same-device APFS clones | H379 |
| Test sandboxes > 256-char paths | short sandbox root | H366 |
| Graph read restarts / owner fact digests machine-bound | graph chain B–K, I, J, root-neutral facts, fleet plan exchange + slice fetch | H300 H308 H315 H337 |
| Stale git index.lock blocks commits | replica reclaimer + fsmonitor | H350 |
| m05/m04/m12 readiness loops | heartbeat first, bootstrap re-run, provider-missing re-run | H345 H346 H360 |
| Claims / file ownership | claims store, writers, warn | H273 H278 |
| Flaky heap test | deflaked | H371 |

## Ready, waiting in the landing train (H380)

| Blocker | Lane |
|---|---|
| `repo test-file` spends ~100 s loading Vitest configs; dry-runs 6 min | H394 |
| CAS never collected automatically (fills in ~45 min) | H395 (stopgap loop running) |
| Fleet takes Rust gates (one-job need, zero-touch endpoint) | H355 s1/s3 |
| Rust gate refuses big blast radius (> 400) | H373 (sharded over fleet) |
| Test timeouts count capacity waits | H384 |
| One agent's half edit breaks `repo` for all | H381 (sealed releases) |
| Half-landed edits replicate; nobody knows who broke it | H382 s1+s2 (edit health, waits) |
| Graph read 12 h, no resume, small plans wait | H383 |
| `repo cargo -p <crate>` unknown crates | H386 |
| Warden pause instead of kill, measured claims, grant inheritance | warden chain + H339 |
| Orphaned cargo after parent dies | H335 |
| Typed waits naming the stuck step (173 prose waits) | H342/H347 |
| bim test crates 259 → 15 binaries; per-file Rust tests | H334 + H369 |
| Fail-fast mount tests | H331 + H343 |
| Kill/decline ledger, per-agent identity, scratch dir | H385 |
| Dependent test crates silently drifting | H387 |
| Leased dev server per agent | H389 |
| Replica conflicts silently lost | H390 |
| Fleet yields to release builds; overlay cleanup | H391 |
| Tool store outside disposable images | H393 |
| Debug/TEMPDIAG prints | H341 + H388 |
| Safe proof overlays (`repo land proof`) | H349 |

## Not yet started (later wave)

Editor behind one boundary / split big wasm (Draw, CAD, requester); browser-mirroring native harness; stable UI test contracts; generated test client; loosened-assertion audit; Windows content-addressed cache.

## Main obstacles today

1. Landing throughput: one train, each land 30–50 min under load ~55; capacity-grant timeouts refused correct stages (H384 fixes).
2. Coordinator overload (32 GB, swap ~11 GB): too many local proofs; now 3-slot limiter + "landing first" rule.
3. Fleet workers mostly re-running readiness (`workspace`/`dependencies` stages) at 17:15: only m06, m13 ready — under investigation.

## User actions still open

- H378 waits for a Bash permission approval in the app.
- m05: Windows Defender exclusion. m09: run `wave-1125/prompt-g1-m09.md` (or provision as g1-m17).
- macOS consent (Network Volumes, Documents) for fleet services on each worker.
