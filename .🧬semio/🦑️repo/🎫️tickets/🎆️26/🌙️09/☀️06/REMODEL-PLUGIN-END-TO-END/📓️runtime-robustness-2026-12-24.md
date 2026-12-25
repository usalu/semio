# 📓️ Runtime robustness (track runtime, 2026-12-24)

## 1. Large-import stall: silent spin fixed and landed; browser cause inferred
- Cause shown natively: when the Source's item stock ran out, `drive_command_ingress` could no longer resume the parked command (`resumed == false`) and returned `CommandPending` every turn, spending and counting nothing. The existing stall limit only counted turns that reached the exchange of a decoded command.
- Fix (live and `~/.rb/rm`, `🐍️command-stall-rm.py`): such a turn counts towards the idle limit and ends the command with `plugin.command-stalled` (localized by the shell's `⏱️command-stall`).
- Laws in `part-6/📥️large-command-ingress`, 7 passed with the other part-6 command laws: commands up to 7 MiB and 60 chunks finish within 7 turns of their last page; a starved chunk command (number 368) is refused typed.
- Not proven: the browser line (`release` demand 32 768, offered 133) is another axis. The fix acts on zero items only; for other axes the host's 300 s no-progress error (point 2) is the guard. The real-length quote removes the known cause of the drained release stock.

## 2. No silent spinning: done in live, not seen in a browser
- `PluginRuntime/⏱️command-stall` + `🚚️handle-turn-drive`: after 300 s of `more-work` without a changed observation, both drains throw `plugin.command-no-progress` naming the step (en, de). Bun law: 4 pass.

## 3. Decoder ledger: partly proven
- The per-command ownership credit is in live and `~/.rb/rm` (`🐍️decoder-ownership-fix.py`), not in `~/.rb/pg`. The law above reads `decoder_owned_bytes` before each shown row: 0, flat.
- Not done: the law with hundreds of photo and video-frame imports, a 40 MiB import and a run; refunds of other retired storage.

## Also changed for the native build
- `tests-05-4/Cargo.toml`: added `semio-plugin-decl-tool-records`, `semio-plugin-decl-viewer-actions`.
- `tests-11-2/Cargo.toml`: added four missing dev-dependencies.
- `~/.rb/rm` only: `request_composed_result` (copied from live), live's per-action import limit (`🐍️import-limit-rm.py`), compiled with the law.

## Others
- 4 ("2 of 36"): not investigated beyond point 1. 5: not started.
- 6: interrupted-run notice after reload is in live (`ShellHost/🧯️interrupted-runs`, 19 pass, not type-checked, not seen in a browser). Run end reasons and memory ceiling are staged, uncompiled (`~/.rb/work/runtime/new`).
- 7: status in `📓️large-content-status-2026-12-24.md`.
- Staged, paused: export percentage and slider follow (`new-framework2`), pointer camera (`new-camera`), preview storing (`new`).
