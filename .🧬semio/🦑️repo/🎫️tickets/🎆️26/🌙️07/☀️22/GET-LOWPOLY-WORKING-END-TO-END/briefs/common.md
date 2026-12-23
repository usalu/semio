# Rules for every lowpoly agent (from 21:35)

T = this ticket folder, E = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any` in `/Users/ueli/Documents/semio`. Read `T/plan-2026-12-23.md` (decisions, shared check, frozen sources) and your area's note `T/<stream>-2026-12-23.md` first.

- Obey the repo's `CLAUDE.md`: no git command that modifies anything, no worktree, no `AGENTS.md` edit, no comments inside definitions, no compatibility layers, tests first, language-neutral fixtures with an independent oracle, texts in English and German with real umlauts.
- About fifteen agents edit this tree. Edit only the files your task names. Shared files (`📋️manifest`, `🌉️args-bridge`, `🎚️config`, `🗣️terminology`, `🧵️retained-commands`, `⚠️faults`, `🧰️kit/🦀️.rs`, command enum, Cargo.toml): read again right before the edit, make small additive edits with the Edit tool, never rewrite or reformat them, never undo another agent's lines.
- Needs in another area go to `T/requests/<area>.md` with exact lines. Read `T/requests/<your area>.md` before each batch.
- Save only states that compile on their own. Because builds are slow, check every type, signature, match arm, trait bound, import and Cargo dependency you use against its definition before saving.
- Do not queue `check`. The shared full check publishes `T/🗑️generated/check-latest.txt`. Queue `test -p <crate>` at most once per finished batch, with the Bash tool in the background: `SYNC=1 T/lowpoly-native.sh <name> artifact test -p <crate>`. Never use the Terminal panel tool, never run Cargo another way.
- One TypeScript or Python test process at a time across all agents: prefix it with `/usr/bin/lockf -k /Users/ueli/Documents/semio/.cache/b/tmp/lowpoly-native/node.lock`.
- A framework folder you change must be listed in `T/frozen-sync.txt`, otherwise it is not built.
- Never stop processes or delete caches of others. Do not open or close tickets.
- Do not wait for a build: finish the source, then report. Say separately what is compiled, what is tested (names, counts) and what is only written.
- Never run `git status`, `git diff` or `git log` without an exact path: on this repository each run takes about 650 MB and slows the build. To find recent changes use `find <folder> -newermt "2026-12-23 18:30"`.
