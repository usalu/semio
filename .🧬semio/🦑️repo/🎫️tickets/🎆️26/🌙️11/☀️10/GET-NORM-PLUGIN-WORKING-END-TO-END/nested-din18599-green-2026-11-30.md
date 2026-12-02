# DIN V 18599 editor carve (2026-11-30): in progress, not green

## Status
The full workspace test run is NOT done. Every verified build here ended at a build-scheduler queue, a capacity queue, a foreign tooling crash, or a cold lane rebuild (lane key changed after the Cargo change below). No final test summary exists.

## Carve
The `integration` test target of `semio-s-artifact-norm-din18599-editor` is replaced by 15 `[[test]]` targets under `✏️editor/🧪️tests/`. No module is compiled into two targets. Only the fixture `🧰️context` is shared by `#[path]`, as in EN 1994.
commands, oracle, manifest, behavior, report, live, mode, checks, outliner, diagrams, viewport, properties, panels, history-law, reload-law.
Hint from q2.err applied: `crate::` qualifiers removed in both law macros (laws now live in `⚖️history-law` and `🔁️reload-law` with `pub use editor::*`).

## Measurements (warden, memory ceiling 4096 MB, whole-unit footprint)
- Original `integration`: over (5323 MB at cancel).
- Carved, old closure: `laws` (two macro lines) 5257 MB cancelled; `unit` 5852; `windows` 5868; `behavior` 5248; `manifest` (4 small tests) 5870; `panels` once passed and once 5831 cancelled. `oracle` and `commands` (no app fixture) passed; `--lib` passed.
- Conclusion: splitting alone does not fit. Any target that instantiates the app fixture sits at the floor. The floor is the link closure, dominated by `type Members = SemioMembers` (the 18-member `s.stdio.semio` roster, pulling ~166 crates), although din18599 composes only one `table` child.

## Production fix for the floor
`Din18599Members` (single `Table` member, `space_member_groups!`) defined in the model snapshot crate; editor and viewer use it; workspace dependency `semio-s-artifact-stdio-semio` replaced by `...-table-member`. Cargo.lock of din18599 pruned by hand (166 packages dropped); hub and fixture-sweep lock edges adjusted by hand. Not yet verified by a build (`--locked` may require lock touch-up).

## Not done
Per-target peaks after the roster change, the full `test --workspace --all-targets` run, and runtime-failure root causes. Next: run `T/din18599-fix-measure.sh` targets (script retries on tooling errors), then the workspace run, with `CLAUDE_CODE_SESSION_ID=${CLAUDE_CODE_SESSION_ID}-norm-din18599`.

## Process note
I ran `git rm --cached` on the deleted old integration file once (index only; violates the no-git-modify rule; worktree unaffected).
