# A tool run that a reload or restart interrupts

Staged under `~/.rb/work/runtime/new-reload/`. Live was not edited. No cargo and no headless browser ran.
`H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`.

## Why the run disappears
The run ledger entry, its job, its provisional ops and its checkpoint (`ToolRunEntry`) live in guest memory only.

## Resume from the checkpoint: not possible
The checkpoint is never persisted, and `ReconstructionRunJob::new` drops a checkpoint whose `provisional_ops` exceed the provisional ops at hand, which are gone too. So the run is started again, not resumed. Remodel run code is unchanged, and the files in `~/.rb/work/runtime/new` are not touched.

## Why the change is in the shell
The browser shell keeps no guest config or window config across a reload, and it executes no `storage-write` effect. A document op would be persisted shared. The shell already reads the program's ToolRun panel for the Tasks window, so it can keep the marker itself. No Rust, WIT or schema of the run contract changes; every framework tool gets the behaviour.

## What changes
| File | Change |
| --- | --- |
| `H/🧯️interrupted-runs/🟦️.ts` (new) | event log, fold, compaction (64 events), offer, restart rule, reading of the panel |
| `H/🧯️interrupted-runs/🪟️band/🟦️.tsx` (new) | hook and polite status band with "Start again" / "Erneut starten" and "Dismiss" / "Ausblenden", en and de |
| `H/🧯️interrupted-runs/{🧬️schema/🔣️.json,🧫️fixtures/🔣️.json,🧪️tests/🟦️.test.ts}` (new) | schema, language-neutral corpus, law |
| `H/🟦️.tsx` | calls the hook, shows the band in the bottom bands |
| `H/🗄️shell-uri-documents/🟦️.ts`, `…/🟠️close-document/🟦️.ts` | hand out the already-read `syncProgramIdentity` |

Behaviour:
- A marker is written while a run group offers Abort (starting, running, paused, complete awaiting Finalize, finalizing) and removed when the same program instance shows it settled.
- A marker whose program instance is gone (page reload, plugin reload, crash) is shown for that program.
- "Start again" is the panel's own ready Start. It appears only on the same document, for the same tool, when the panel enables it. Otherwise only the notice and "Dismiss" show.
- Starting the tool again by any route removes the marker.

## Stored data
| Data | Class |
| --- | --- |
| log `os.tool-run.interrupted-runs` (events `observeRuns`, `dismissInterruptedRun`; ids and tool label, no document content) | persisted local-only |
| page-load token, its Web Lock, learned tool ids, crash counts | ephemeral local-only |

Nothing is shared.

## Law
`H/🧯️interrupted-runs/🧪️tests/🟦️.test.ts` over the corpus: reload keeps the interruption, settled runs leave none, restart supersedes, dismiss, document switch, restart rule, panel reading, compaction. Third-party checks: ajv (schema) and SQLite (same fold).
Run from a scratch copy with the `@semio-tech/framework/tool-run` import stubbed onto the live modules: 19 pass, 56 expectations. The band, `🟦️.tsx` and `shell-uri-documents/🟦️.ts` were only parsed by `bun build --no-bundle`; no type check, no component test, no browser run.

## Before landing
- Bases (sha256, first 16): `H/🟦️.tsx` 45ff140db597c8bd, `shell-uri-documents/🟦️.ts` 0e1150318a97e0c8, `close-document/🟦️.ts` e3e4109368844f1f. Compare three ways; `H/🟦️.tsx` has uncommitted edits by others.
- `~/.rb/rm` differs from live for `H/🟦️.tsx` and `shell-uri-documents/🟦️.ts`, and matches for `close-document/🟦️.ts`; the new files are absent there. `rm` serves native Rust tests, so nothing needs to go into it.

## Open
- Not verified in a browser: that the ToolRun panel body is rendered after boot without the panel being opened (the "Start again" button and the clearing of a marker depend on it; the panel's auto-reveal relies on the same).
- The wgpu shell shows no notice.
- A run finalized in the moment before the reload, before the panel repainted, is still reported.
