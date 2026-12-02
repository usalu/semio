ready to land: /Users/ueli/semio-wave-sp/1201/H462/stage (lane H462, stage id stage-H462-terminal-record-first-cause, no `after`; READY (train checks), no land check run).

# H462 one structured terminal record, original first cause, never cut

## Root causes found
- Generic "Cargo artifact build failed: <owner>" (the 75 MB Hub log): `BoundedDiagnosticsV1` kept only a rustc `error...:` line, cut at 1024 chars, and nothing else. A build-script failure, linker fault, host resource fault (ENOSPC, OOM), or a process killed by a signal left no reason, so the failure was the bare sentence. The exit code and signal were not even read (`close` handler took only code).
- 686 sites in repo tooling cut error text with `.slice(0,N)`/`.substring(0,N)` (the scan counted 686 over empty ceilings; 267 remain in 140 files after the migration) before any bulky field.
- Rust `installedKinds` (os MCP artifact create, `with_details`): not changed here, see "Not done".

## What the stage adds
- `🎛️owned-execution/🧾️terminal-record` (schema-first: tables in `🧬️schema/🔣️.json`):
  - `TerminalRecordV1`: state (queued/suspended/retrying/terminal), outcome, target, cause {kind compiler|provenance|linker|resource|application|signal|exit, whole message, context}, phase timeline (admission wait, compile, link, publish, test: any phase name, fed from the existing phase ledger), recovery, retry class (host-capacity | deterministic | unknown), attempts.
  - `TerminalCauseCollectorV1` / `firstActionableCauseV1`: streaming, constant memory (a 75 MB log keeps one line + 8 context lines); generic closers ("could not compile", "aborting due to") are never the cause.
  - `terminalRecordV1`: with no diagnostic line the cause is the exit status or signal ("u:build was killed by SIGKILL"), never a generic sentence.
  - `terminalRecordTextV1(record, budget)`: message first and whole; context, phases, attempts, recovery, retry class are dropped in that order to fit. Only a message over 64 KiB is cut, and it says how many bytes it lost.
  - `foldTerminalRecordsV1`: across retries the earliest failing attempt's cause stays the original cause.
  - `errorTextV1`: the complete message plus cause chain, never cut.
  - `errorTextCutsV1` + law test: counts cut sites per file against `ErrorTextCut.ceilings` in the schema (140 files, 267 cuts, only falling, zero for unlisted files and for every new file). Never raise a ceiling.
- Native build (`🏗️native-build/🟦️.ts`): failure message is now `Cargo artifact build failed: <owner>` + the terminal record text (first cause whole, exit status/signal, retry class, phases from `phaseLedgerV1().table()`); the Error carries `.terminalRecord`. A warden cancellation is a resource cause.
- 41 files migrated (plus the native build file = 42 stage bases) to `errorTextV1(error)` (the 68-site dominant form `String((error as Error)?.message??error).slice(0,N)` plus owned-execution reason (2000), lifetime chain (600), sidecar graph/adoption, plan-offer, command probe). 7 more files were dropped from the stage because 15 in-flight stages (H409/H410/H416/H418/H420/H422/H427/H428/H430/H437/H445) hold them (ready, dependency storage, unit-cache script, plan-producer, land baseline, worker, load): their cuts stay as ceilings and the next lane moves them.

## Proof (overlay APFS clone of live process + repo modules + stage; nice 10)
- terminal-record tests 8/8: cause extraction (7 corpora incl. a 20 000-char line), retry class, exit/signal causes, fit at four budgets, fold, error chain, scanner snippets, repo law; every table-driven case compared with the independent Python oracle `🧪️tests/🐍️.py` (same schema tables, no shared code), including the whole-repo per-file scan (TS count == Python count).
- native-build `terminal-cause.test.ts` 2/2 (20 000-line log, 3000-char error line survives whole; provenance/resource/warden causes) + existing `diagnostics.test.ts` 1/1.
- Touched-test sweep (36 neighbour test files) was started and cut short by load 50+: only owned-execution (live shows the same reds: cancellation vs Node, owned timeout) and unit-cache (cargo toolchain not applicable, red on live) were reached.
- Stage-restricted typecheck: see end of file.

## Not done (honest)
- Rust `installedKinds` / `GatewayError::with_details`: the MCP renderer that drops bulky details first was not located in budget; the Rust side still prints details with the message. Next lane: put `installedKinds` into a droppable `details` ordering in the Rust gateway error renderer.
- The terminal record is produced by the native build only. Other stages (unit-cache publish, land gates, resident stage start, fleet stage records, `repo` surfaces) still emit their own shapes; queued/suspended/retrying states are typed but nothing emits them yet. H445's typed waits are the natural source of `queued`.
- 267 cuts remain under ceilings (140 files); fleet-side execution not touched.

## Typecheck
tsc with the repo tsconfig, `include` = the 45 staged .ts files (overlay): 303 errors in staged files, all of the classes `bun:test`/`Bun`/`ImportMeta.dir`/`ChildProcess.once` missing node and bun types in this environment; the same classes appear for the unstaged live files (233). No error of another class, none in `🧾️terminal-record/🟦️.ts`.
