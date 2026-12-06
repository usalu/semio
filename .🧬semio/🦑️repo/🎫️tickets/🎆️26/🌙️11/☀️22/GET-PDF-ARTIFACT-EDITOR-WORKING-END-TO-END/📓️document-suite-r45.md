# Document Suite r45

## Verdict

The English failures are not English-specific and not a document open or save failure. The earlier `natural-file.archive-not-persisted` problem is gone: `en: open doc.pdf` and the first edits pass. The failures are a guest liveness stall: a retained command never reaches `command-complete`, holds the plugin lane until the host gives up after 300 s, and every later step in the same browser fails or waits. German was not yet reached (the suite order is all `en` steps first), so "German passes" is untested in r45.

## First failure (r45, `a-dZAN7J/suite-document.log`)

- `docA-en`: cases 1 to 4 pass (clear author, set-info, keywords, creator). Case 5 (`set-info-field producer`) starts and the step then fails with no further verdict. Console (`document/console-docA-en-en-US.log`): `[os-shell] command stalled: stdio-pdf noteShellCommand has held stdio-pdf#2's lane for 5000 ms (continuation 3108/16, guest status more-work, ingress command-pending)`.
- `invalid-en`: the first 7 refusals pass, then `set-open-action` stalls (`input #40 ... plugin.command-ingress-stalled ... continuations=4246/16`), and every later invalid case fails because the lane is held.
- `inline-en`, `transfer-en`, `fixtures-en` pass; `encrypt-en` stalled at 100 percent CPU in the renderer for 16 minutes (see Hang).

## Own reproduction (host `.cache/b/p/m/pdf-doc-fix-1`, fixtures from `a-dZAN7J/f`)

- `invalid-en` on a fresh host: stall after the `set-open-action uri without address` refusal (`noteShellCommand`, continuation 5401). The single case alone passes.
- Probe `probe-document-stall.ts` (new, repeated `set-info-field`): every act takes 6 to 9 s, and the 4th act stalls. Evidence: `🗑️generated/doc-fix/p2/journey.json`.
- Measures during the stall: 3970 worker turns in 3 s, each `status: more-work`, `events 0`, `patches 0`, `drivePolls 0`, `driveStopped: carried` (the drive stops after one poll because `commandIngress.tag` is `command-pending`, so `shardTurnCarriesNothing` is false and each turn crosses to the host). The main thread is idle (CPU profile: 2685 of 4000 ms idle); the work is the guest in the shard worker.
- Not storage: host log and error are empty, no network wait, no `folder` warnings. The earlier dev event log fix holds.
- Signature is identical to `🌙️11/☀️19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS/browser-native-recovery.md` (WFC: newest 1000 turns `MoreWork`, empty, carried, ingress `CommandPending` for one sequence) and `🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/native-browser-guest-stall.md` (retired command owner advances one tiny step per three turns). So it is a framework retained-command liveness defect, not PDF code.

## Probable cause (not proven)

The staged wasm was built from a tree with many uncommitted, concurrent edits in the job/budget/receiving and time-travel crates (`🧰️framework/🔨️modules/🧵️job/…/🪙️budget/📦️stock`, `⏱️context`, `🛬️receiving`, `🔌️plugin/⏪️time-travel`, `⚛️reactor/🎟️context/🌉️call`; `git status` shows about 20 modified files there, and `acknowledge_return_rows_locally` changed to return `Result`). A per-turn fixed grant cost (about 4 KB and 12 items per refresh, per the WFC note) that is not paid back leaves a retained command with no budget to advance; the command stays `command-pending` with fixed work per turn. State growth (every edit and shell note adds history) moves the stall earlier, which matches "after 4 to 40 commands". The in-guest cause cannot be read without a wasm rebuild: there is no names section and the guest has no stall probe.

## Fix and what needs Rust

- Product fix needs Rust and a wasm rebuild (job budget stock / command-ingress ladder). I did not change Rust and did not rebuild. Concretely a rebuild from a settled tree plus guest probes at `command_ingress` (`⚛️reactor/🔄️turn/⌨️command-ingress-turn`) is the next step; compare the stall probe on the old staged wasm (a-Vjr3cb) and the new one to confirm.
- Harness (done): `journey-kit.ts` `runSteps` now bounds every step with `PDF_STEP_DEADLINE_MS` (default 20 minutes). A step past it records a failing verdict (`step exceeded its N ms deadline and was abandoned`), the browser is closed, and the next step runs, so one stalled step can no longer hold the suite. New suite processes pick it up; r45's running process did not have it.

## Hang (`encrypt-en`)

The r45 `suite-document` child waited in `encrypt-en` with the renderer at 100 percent CPU and the same stall warnings (`console-encrypt-en-en-US.log`: `noteShellCommand ... continuation 3361/16`, then `input #90 noteShellCommand refused ... command-ingress-stalled`). It is not a password dialog or a save: the reopen consoles up to `rc4-40` show the encrypt/save/reopen loop ran, and the stalled command is the shell note after it; the step had no wall bound, so it ran until the 300 s command wall per stalled command. I sent SIGTERM to r45's `suite-document` child (pid 92517, `sweep-document.ts docA-en invalid-en … encrypt-en …`) only; the acceptance runner moved on (`oracle-document` then `suite-protected`).

## Files

- `journey-kit.ts` (step deadline)
- `probe-document-stall.ts` (new probe, CDP profile and turn measures)
- `🗑️generated/doc-fix/` (run script, logs, probe output; own host stopped)
