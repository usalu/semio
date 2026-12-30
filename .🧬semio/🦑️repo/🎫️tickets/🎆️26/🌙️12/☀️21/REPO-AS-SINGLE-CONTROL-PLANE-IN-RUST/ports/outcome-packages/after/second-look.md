# second-look.patch

30 files, cut from live on 2026-12-23 after `first-look.patch` went live. SHA-256 `c0c14201c45d9cace7c3bad69f109f3c169bdafc68d33181e6b5294b2c620171`. Cut again at 19:10 because live changed `🖼️cache-images`; same content.

## What changes

1. **Wrapper lines of a run.** `📜️run-record/🔖️reference-line` recognises "Run … / Lauf …" lines. It builds its pattern from the authored texts `run.started` and `run.finished`, so a changed text is recognised without a second edit. The failure tail of a remote operation and the cache image collection both use it. The tail also drops the German progress lines ("[repo] arbeitet seit", "Lese den Projektgraph-Ausschnitt").
2. **`test-file` with a missing file.** Every missing file is named, the others run, the exit code is not 0. Only a call without any existing file is refused at once, and that refusal now names all of them. The native planner leaves a call with several files and a bad one to the front door.
3. **`fleet why-not-ready`** declares its own option `--json`. `--state` was only declared for `fleet status`; nothing reads it here. The help page of `why-not-ready` now lists this option instead of all options of `fleet`.
4. **`worker-warden-intervened` without counters.** Rust now leaves the three counts out, as TypeScript does; so does the Python oracle. Shared vector: `🔢️uncounted.json`, written by the Python oracle.
5. **Doctor.** Unmeasured values read "unknown" / "unbekannt" instead of "n/a". The word is the authored text `unmeasured`. A command, which has no language, keeps its placeholder.
6. **Unknown options in the native front.** By reading: no native reader ignores one, so no twin of the door's refusal is needed. `fleet status`, `session` and `cache status` refused with exit 1; it is 2 now. `cache status` no longer calls such a refusal an internal error.

## Checked

- TypeScript: 125 test files next to the change. 15 stay red with the same failures when live's versions of these files are put in.
- Outcome law: 1973 sentences, 468 cases, 66 findings, as before.
- `reverts-live.py` lists 55 lines, all intended: 51 from `first-look.patch`, the two compact catalogue copies (regenerated, one line each) and the two refusals of point 6.

## Not checked

- Rust is not compiled: `semio-framework-repo-doctor`, `-repo-fleet-status`, `-repo-cli-fleet-command`, `-repo-test-file-plan`, `-repo-cli-cache-status-command`, `-repo-cli-session-command`. `repo-cli` depends on them.
- The three exit codes of point 6 have no test of their own.
