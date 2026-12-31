# Futile refresh of generated outputs

All paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/`.

## Today

1. `🟦️.ts:365` lists the program with the compiler (`--listFilesOnly`).
2. `🟦️.ts:367` keeps only the generator contracts that own a listed file (`🏭️generated-inputs/🟦️.ts:234`), then asks which of them are stale: oldest read output older than newest input (`:191`). An owner that settled is remembered (`generated-asked.sqlite`) and not asked again until an input moves.
3. `🟦️.ts:371-372` calls the owners (`repo run-many`) with a bound of `staleRefreshMs` = 300 s. A failure or timeout only lists the targets as `unrefreshed`. Nothing is remembered, so the next check pays again.
4. `🟦️.ts:407-412` after a check with diagnostics, asks the owners of outputs that failing sources import, again up to 300 s, including owners that just failed.

## Why the four were asked for (measured)

`--explainFiles` of one test (`🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts`, 5093 program files) loads all four outputs:
test -> `🌡️host-capacity` -> dashboard installation -> native build -> `🛠️dev/📸️cut` -> plugin driver stages -> plugin registry -> UI manifest (`📜️ui-contract`, `🪪️manifest`, `🎚️ui-axes`) and -> kernel package -> actor shard client (`🎭️actor`).
The files are needed by the compiler's definition. Goal 1 already holds; the deep import chain is a separate problem (import knot, `design-import-knot-typical-changes-2026-12-30.md`). Which file the 1-file run of `bigcheck` named is not recorded (the command line is truncated); the chain above is for a file of the same folder tree.

## Where the 300 s go (`bigcheck.log.out`, g1-m16)

- 0:31 asked. 0:31-1:00 source snapshot (22 s).
- 1:00-3:25 graph service start and project graph slice.
- 3:25-5:30 build tool preparation (dependency verification, tool storage, tool index of ~11 700 entries). No generator had started when the bound ended. `framework-rs:generate` compiles Rust after that.

So on a worker the refresh cannot finish in the bound.

## Cure

A refresh gate, a port of `runTypecheckV1`, set by the command (`⌨️command/🟦️.ts`):

- worker step (`SEMIO_TEST_PLACE=worker`, set by both fleet worker paths): no owner is asked; all stale targets are named with that reason within seconds. The failing-source question is skipped with one line.
- an earlier refresh of the same target for inputs at least as new failed within the retry window (1 h): not asked again; the line says how long ago and which command refreshes it. Stored local-only in the generator cache.
- otherwise unchanged. A failure or bound records the refusal; a cancellation does not.
- the failing-source question never repeats a target already listed as `unrefreshed`.

Held targets stay in `unrefreshed`, so the result keeps the line "... used as they are (not a proof against their regenerated form)".

No probe for "no graph at hand": there is no cheap query, and the refusal memory covers the second check.

## Files

- new `🏭️generated-inputs/⏳️refresh-gate/`: `🟦️.ts`, `🔣️.json` (retry window, texts en/de), tests with neutral cases.
- `🟦️.ts` (gate calls), `⌨️command/🟦️.ts` (sets the gate).
- not touched: `🔣️.json` and `📖️texts/🔣️.json` (built into the native program).

## Dangers

- A worker no longer refreshes even if its graph is warm; a change that needs new generated output is judged against the replicated old one, and the result says so.
- A transient failure (no capacity) suppresses the retry for 1 h.
- `🟦️.ts` is in the sync service's code digest.
- The Rust twin (`⌨️command/🦀️.rs`, `🏃️local/🦀️.rs`) is not changed.
