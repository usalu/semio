# Lane RM: workers looping in stage repo-mcp

## Findings (first errors read from `origins/<id>/ready-log-repo-mcp*.txt`, `ready-timings.json`, `ready.json`; `fleet status` shows none)
Every loop is the same shape: the stage compiles repo-cli from the replicated LIVE tree (20-60 min on a 16 GB mini under swap) and fails on something outside the worker:
- m02: 40 runs, exit 1/2/75, 1000-1500 s each; tool-dispatch probe exit 1 of the built binary; "still running after 2435 s" under swap admission holds.
- m10: built binary panics in the dispatch probe (exit 101, consistent with the vanished `argvEnvironment` key IN found); also stalls/interrupts.
- m11: "Insufficient physical compiler initial headroom: 3.8 GiB free of 4.0 GiB after 1813 s" (disk 11.6 GiB free), 175 attempts.
- m15: peer half-edit, `RetainedEquality` / `ArtifactDialect` derive errors in the live tree.
- m12: peer half-edit, `read_restart` missing in `semio_framework_attest::record` (now ready, refreshing in background).
- m18: "Complete compiler descriptor inventory required" (cache custody), now waiting on memory-low.
- m07: exit 1 in `build:neutral-child`; m03: silent 10 h, same stage.
- Green adoption never took effect: where the new code runs (m07, m11) the log says `[green] no usable green generation of darwin-arm64 (incompatible); compiling the live tree`. m02/m10/m15/m18 run code older than LGN (no `[green]` line at all; replica delivery, lane RB).

## Root cause of "incompatible": no green receipt carries the current contracts
Only ONE receipt exists (`fleet/green/darwin-arm64/...-e32d210f...json`, 15:17 12/09). Its host-capacity schema and `policy.json` contract digests differ from the tree (I computed them: 2 of 4 differ). Installs 17:15, 20:41, 22:40, 00:32 (4ed53ae9a64d) published nothing, because `publishGreenRepoReleaseV1` recomputed the contracts from the LIVE tree and refused ("the contract files of the checkout are not the ones the binary embeds"): the tree moves while an install runs (the ledger schema was edited 01:24, after the 00:30 build). Reproduced on the installed binary. So the supply of green generations was dead after the first one.

## Fix (schema-first, TS only; the Rust reinstall flight already sets `heal`)
- Policy `contractsRecord: "green-contracts.json"` in `...green-generation/🧬️schema/🔣️.json`.
- `recordGreenContractsV1` (`💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts`): the frozen release build writes the contract digests of ITS source cut (`cut.root`, verified verbatim-embedded in the binary) next to the binary, bound to the binary's sha256, temp file + rename; never throws. Called in `buildFrozenRepoReleaseV1` (`📦️release/🟦️.ts`) after the build output is placed (also when the payload was restored from the fleet).
- `publishGreenRepoReleaseV1` reads that record (`recordedGreenContractsV1`), never the live tree; no record or another binary means "not published" with a clear reason.
- "Current is stale" semantic (LGN round 3: `heal`, `stale` selection, Rust `background_command`) is in place; with this fix each install and each heal flight that compiles now republishes, so the next heal flight can adopt it.

## Verified by
- `bun test` green tests: 10 pass, 0 fail (new: publication uses the contracts of the build's cut though the live tree moved on; record bound to binary digest; negative: no record not published). green-generation library tests: 8 pass.
- Release test file fails to load, from a peer's half-edit (`rootDevPlaygroundPreparedChildV1` missing in `🎛️commands/🛠️dev/🌱️birth/📨️playground-request`), not from this change. `repo test-file` fails on the same import; I ran bun test directly.

## Not done
- No worker was watched reaching ready from green: it needs (1) an install on g1-server from a tree whose contracts are stable (lane IN; it will publish a receipt now), and (2) replica delivery of the LGN+RM code to m02/m10/m15/m18 (lane RB). Check afterwards for `[green] installing the green generation` in `ready-log-repo-mcp.txt` and a new file under `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64/`.
- Contract churn remains the limit: any behavioural edit of the four contract files invalidates every receipt until one install on any host publishes again; workers compile in the gap.
- No Rust change in this round (nothing to reinstall for it); linux/windows have no receipts until an install there publishes.
