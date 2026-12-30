# 📏 Agent rules, 27 December

Read `CLAUDE.md` and `design.md` (this folder) first. TICKET = this folder. APP = `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Goal
`https://sourcing.semio-tech.com` must be production-ready: complete, interactive, fast, robust, English and German. The site is static (GitHub Pages): no hub, no server.

## Hard safety rules
- The worktree replicates to other machines within a second and others edit beside you. Never delete a file you did not create in this task. No `rm -rf`, no deletion or move through a variable, glob or computed path.
- No git command that changes the tree or repository, no worktrees. Never edit `AGENTS.md`. Never stop processes you did not start. Never touch `/Users/ueli/Documents/sourcing.semio-tech.com`.
- Never open or close tickets or goals. Never ask the user; decide and record the decision.
- Re-read a shared file right before you edit it, make the smallest edit, never write back an older copy.

## Tools
- `export PATH="$(dirname "$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)"):$PATH"`; `bun test "./<file>"`. The shell is zsh: quote globs and emoji paths. Python: `uv run`.
- No cargo, rustc or `repo` build unless your brief says so: the coordinator compiles everything together.
- Site under test: `http://127.0.0.1:6391/` (build of 26 December 17:01, `~/t/site/sourcing-d`). Do not restart it. Source is newer than that build: before you call something a defect, check whether the source already fixes it.
- Browser: Playwright Chromium as the existing probes do (`probe-kit-dec26.ts`, `journeys/`). One browser at a time per agent; close it. Only agents told to use a browser may start one.
- All output goes to `TICKET/🗑️generated/<your name>/`; findings to one markdown file `TICKET/<your name>-dec27.md`.

## Code
- Test first: a language-neutral JSON case where one fits, a unit test beside the code, a third-party cross-check where one exists.
- Concise, no comments inside definitions, docstrings start with a fitting emoji, English and German for every visible string, no legacy paths, no new runtime dependency, paths under 256 characters.
- Unknown is absent, never 0 or an invented value.

## Report
Final message under 250 words: defects (severity, evidence, cause with file:line, fixed or not), files changed, what you ran with its real result, what is unverified. Never report a check you did not run.

## Build tree S26 (from 20:50 on, replaces "source" everywhere above)
- On 27 December 02:50-04:00 the replica rolled about 1,400 files of this machine back. The complete state before that is `/Users/ueli/Documents/.semio-recovery-20261227-024651/worktree` (BASE, read only, never write there).
- S26 = `/Users/ueli/t/s26` is a private copy of BASE, same folder layout, not replicated. **All product edits go to S26 only**, not to `/Users/ueli/Documents/semio`. The coordinator builds from S26 and merges S26 into the shared tree at the end, using BASE as the common ancestor.
- The ticket folder (notes, probes, outputs) stays in the shared tree.
- S26 is shared by all agents of this ticket: the rules on small edits and rereading apply. S26 already contains the late fixes of 26 December that no build has shipped yet; look there before fixing anything.
- Use your own subfolder of the scratchpad for scripts; never run a script you did not write.

## Memory limits (28 December, binding)
- This 16 GB Mac panicked twice because our builds exhausted memory (three linkers and two type checks at once). The disk images were not the cause.
- One heavy job at a time on the whole machine, announced by the coordinator. Rust builds and tests: `JOBS=1`. Never two type checks (`tc.cjs`, `tsc`) at once, never one beside a Rust build, no browser beside either.
- Start heavy commands through `repo --language=en capacity run --memory=<MB> --jobs=<n> -- <command>`; the memory guard ends what has no grant.
- Codex works on its own sourcing line in the shared tree (ticket `26/09/01/SOURCING-END-TO-END`). Do not edit product files there; S26 stays our tree.
