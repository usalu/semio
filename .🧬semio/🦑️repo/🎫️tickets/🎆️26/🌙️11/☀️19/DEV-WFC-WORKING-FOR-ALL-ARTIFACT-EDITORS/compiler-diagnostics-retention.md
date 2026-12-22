# Compiler diagnostics retention in the native component pass

## Cause

The diagnostics were not lost by Cargo, the JSON parser or the rustc wrapper. `--message-format=json` errors reached the driver.

- The console got them only as `attemptFailures`, printed once after the whole run (`bitmap-14.log` lines 10199-10245), plus one shortened "first compiler error" line live (line 10161).
- The report and the thrown failure were built only from stderr (`errorCaptures`, `stderrTails`), which in JSON mode holds nothing but `could not compile`.
- The `cargo-<pass>.log` holding the rendered text is in the run's `l` directory, which was gone after the run.

## Change

- `🧩️component-pass/📣️diagnostic.ts`: `createCompilerErrorsV1` replaces `firstFatalCompilerDiagnosticV1`. Rendered error text is printed as it arrives, deduplicated by unit and text, bounded by the driver policy (`failureLinesPerUnit`, `failureLinesTotal`, `stderrLineChars`). The latest attempt of each pass supersedes earlier ones in the report and failure. Warnings and failure notes stay in the log file only.
- Thrown failure: bounded to `stderrTailLines`. Report: new "Compiler errors" section as a preformatted block, so source gutters and `|` survive.
- `nativeBuildPassEvidenceV1`: a pass that ended only on compiler admission (existing typed tempfail evidence) shows a bilingual notice instead of `could not compile`.
- Labels `compilerErrors`, `compilerErrorsTitle`, `compilerAdmissionExit` (en, de).

## Verification

Tests: see `🧪️tests/🔎️diagnostic.test.ts`, fixture `🔎️diagnostic.json`, oracle `🔎️diagnostic.oracle.py`.

| Suite | Pass | Fail |
|---|---|---|
| component-pass `🔎️diagnostic.test.ts` | 13 | 0 |
| failure-diagnosis | 8 | 0 |
| `📣️diagnostics` | 7 | 0 |
| `🧪️tests/diagnostics.test.ts` | 6 | 0 |
| `📈️telemetry` | 5 | 4 (same 5/4 before the change: "Original parent Script process invocation required") |
| component-pass `🔎️startup.test.ts` | 0 | 1 (same before: imports `withNativeBuildStartupPhaseV1`, which `📣️diagnostic.ts` does not export) |

`bun build` of the driver succeeds. `tsc` reports no error in the changed lines.

Not verified: the driver wiring end to end. The stub driver tests run real Cargo and no build was run.
