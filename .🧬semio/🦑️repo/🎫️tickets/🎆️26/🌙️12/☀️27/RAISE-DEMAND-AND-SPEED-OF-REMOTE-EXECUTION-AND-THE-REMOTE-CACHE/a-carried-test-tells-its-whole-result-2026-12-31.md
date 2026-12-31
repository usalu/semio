# A carried test tells its whole result

Stage `~/.local/share/semio/a-carried-test-tells-its-whole-result-stage`, sum `15ba18551bff3dd5cac8fd518c79242b7fbfb48954dd33c0d433e258d79f6002` (7 files). Nothing was run: only single-file syntax checks (`bun build --no-bundle`, `ast.parse`, `json.load`).

## Cause
`B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`, `O` = `B/🚀️offload/🛰️remote-operation`. Line numbers are of the live tree.

- "no test ran": `O/🩻️cause/🟦️.ts:60`. The worker passes no mode, the reader assumes Bun, finds no Bun failure and no `(pass)` line, and takes `error: test failed` for a load error.
- Lines lost, worker: only stderr is streamed (`B/👷️worker/🟦️.ts:407`; stdout is only captured, `:400`). The `test … ok` lines and counts are libtest stdout. The worker still has all of it and puts the last 6000 characters into `tail.stdout` (`O/👷️worker/🟦️.ts:207`).
- Lines lost, client: on a fault the whole result, `tail.stdout` included, is dropped (`O/🔌️client/🟦️.ts:305-307`); the command writes only the fault text (`O/⌨️command/🟦️.ts:208`). The fault tail comes from stderr first (`O/👷️worker/🟦️.ts:159`).
- First failure cut in the middle: the `First failure` line is the native run record (`🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🦀️.rs:386`), which keeps one line of the panic. Rust, not changed here.
- That stdout reaches the worker on stdout (not merged into stderr) is inferred: the requester log holds cargo's `Running` lines and no libtest line. The real stdout was never kept anywhere.

## Changed
- New `O/🧾️cargo-report/` (schema with bounds and en/de texts, reader, cases, test, Python model). Reads the whole streams on the worker; only bounded text travels: 64 programs, 100 failed names, 240 characters a name, 6000 characters for the first failure (message, left and right each keep beginning and end).
- `O/🩻️cause/🟦️.ts`: in mode `cargo-test` the report is the cause, so it travels in the fault text; client, command and the operation schema are unchanged.
- `O/👷️worker/🟦️.ts`: passes the mode for a carried `action=test`; on success appends the report below `tail.stdout`.
- Exit codes unchanged.

## Order and overlaps
`after`: `a-carried-source-is-its-own-root-stage`, `any-machine-reads-files-of-any-other-stage`. Both change the worker from the same live base, so the worker base here is their three-way merge (`diff3 -m`, no conflict; sha256 `03cb5b29…`). It matches live only after both landed and were merged that way.

Also holding the worker: `any-machine-reads-files-step-3-programs-stage` (same text as the any-machine one), and older stages whose base live has left (`banned-tests-policy`, `test-guards-a`, the `b7`/`check-b7`/`common-batch` families). Also holding the cause module: `m01-bring-repo-library-stage` (base no longer live); `old-type-findings-mended-stage` is landed.

## Tests to run
- `O/🧾️cargo-report/🧪️tests/🟦️.test.ts`
- `O/🧪️tests/cause.test.ts`
- `O/🧳️carried-source/🧪️tests/🟦️.test.ts`

Red on the base text: test "a failed carried test never says that no test ran …", assertion `expect(failed!.answer.fault.en).not.toContain("no test ran")`. The other imports of the new module are dynamic, so the file loads on the base.

## Doubts
- Programs and count blocks are paired by order (stderr and stdout are separate). A `harness = false` program in the middle leaves the counts unassigned; only the totals and names are then given.
- Cargo stops at the first failing program; later programs are not listed, because nothing names them.
- A run stopped by its time limit still answers only "exceeded its timeout": the worker does not call `finish` then (`B/👷️worker/🟦️.ts`, `finishCheckout`). The report would need a change there.
- A success now carries a report below the last 6000 characters of stdout, so `tail.stdout` can exceed that figure; no schema bounds it.
- The libtest stdout in the cases is written by hand in libtest's format; the stderr lines of the first case are from `pack-run-1-run.log`.
- The expected values in the cases were written by hand and not yet checked against either implementation.

## Booking (analysis only)
- Decided in `O/⌨️command/🟦️.ts:153` (`--memory`, else `remoteRequestMemoryMegabytesV1`, `O/📏️measured/🟦️.ts:48`). For `cargo carried` that is the declared 2048 (`O/🧳️carried-source/🧬️schema/🔣️.json:69`), or 1536 for `check` with `parallelism=1` (`:58`). The worker cannot book less: the declared value is also the floor (`O/📐️policy/🟦️.ts:183-200`).
- Peaks: the client records the worker's measured peak (`O/🔌️client/🟦️.ts:309`), but only for one `test-file` or a workspace-measured operation (only `cargo check`, `workspaceMeasured`), and never after a fault (`:305-307` returns first). Nothing is recorded for `cargo carried`.
- Also, by reading only: the record is written under `input.memoRoot` (`O/📏️measured/🟦️.ts:41-44`), which `repo fleet run` creates as a temporary folder and deletes (`O/⌨️command/🟦️.ts:153`), while it is read from the checkout's store (`:18`, `:32`). So records from this command seem to be lost. To be verified by a test.
- To book from records: write them to the checkout's store; record on failed runs too (status 101); key by action, configuration, sorted packages, target and parallelism (the source folder path is different each time); add a `cargo carried` rule with a floor below 2048 (for example 1024), the unmeasured value 2048 and the margin of `checkoutTestNeedV1`, treating a memory kill as "at least"; requester and worker must apply the same floor. 825 MB with that margin would then be booked instead of 2048.
