# 🧰️ Brief: correct plugin compile errors in live-next

Goal: every crate of your list compiles again, with a clean long-term correction. Work only on the files of your plugins.

## Where
- Repository: `/Users/ueli/Documents/semio`. Edit ONLY below `.cache/native-mcp/live-next/` (called N), a clone of the live tree. Never write into the live tree, `.cache/native-mcp/src` or any other clone.
- Ticket folder: `T=/Users/ueli/Documents/semio/$(ls -d .🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE-SEMIO-MCP*)` (run from the repository root; quote it, paths hold emoji).
- Your errors: `python3 "$T/log-errors.py" --crate=<part of the crate name> .cache/f/remote-operations/day/plugins*/cargo.log`. Paths there are relative to N.

## Why the errors exist
About 20 machines publish edits; a change often arrives in part (a caller without its definition), or an older version overwrote a newer one. So look for the missing half BEFORE writing anything:
1. `python3 "$T/published-grep.py" '<regex>' '<part of the path>'` searches every published version and shows which one live-next or live holds.
2. The frozen copy `.cache/native-mcp/src/` compiled on 22 December: `diff` the same file there. It may hold our text that was overwritten.
3. `.cache/live-tree/view/` holds live-next plus newer publications that are held back because they are incomplete (energy, bim, remodel). Single files or parts of it may be the missing half.
4. `python3 "$T/peer-read.py" g1-m21,g1-m15,g1-m01 < paths.txt` reads named files from other machines, read only. Use it rarely, only when 1 to 3 do not help and the author is known.
If a lost version is found: three-way merge (`git merge-file`), keep what both sides added. Only if the missing half exists nowhere, write it yourself, after how neighbouring code does the same thing.

## Rules
- No compile here: no cargo, no `repo run`, no builds, nothing sent to other machines. You may check syntax: `~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc --edition 2021 -Zparse-crate-root-only <file>`.
- So read signatures carefully, and look for further errors of the same kind in the same crate and the crates behind it (a crate that failed hid its dependents): every caller of a changed name, every match over a changed enum, every field of a changed struct.
- Never weaken, skip or delete a test or a check to get rid of an error. No stubs, no `todo!`, no `allow` attributes, no compatibility layers.
- No comments inside definitions. Docstrings start with a unique, fitting emoji. Text for users in English and German, as the neighbouring code does.
- A new dependency needs the entry in the crate's Cargo.toml, in the workspace table if the crate uses `workspace = true`, and in the lock files: name it in your report, the lock files are corrected centrally.
- No git command that changes anything. No bare variables in `rm`. Keep every command under one minute and searches narrow (`grep -r` inside one plugin, not the whole tree).
- Do not touch: `🧰️framework/`, `🌎️hub/`, plugins that are not on your list. If the right correction lies there, report it with file, line and the text you propose.

## Report
Write `$T/live-tree/plugin-errors-<your letter>.md`: one row per corrected place (file, cause, where the missing half came from, what you changed), then what is still open, new dependencies, and which hub components need a second check. Your last message: the same in at most 15 lines.
