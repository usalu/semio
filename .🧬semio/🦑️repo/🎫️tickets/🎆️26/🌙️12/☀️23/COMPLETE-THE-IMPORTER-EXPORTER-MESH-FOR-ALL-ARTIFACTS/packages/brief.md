# 📋️ Brief for every work package

You own the import/export cells of the artifacts named in your prompt. Read `CLAUDE.md`, then `../plan.md` (target matrix, what "done" means, working rules), then your audit under `../audits/` (it may still be in progress; begin with your own reading and use it when it lands).

## Order of work
1. Write `packages/<package>/cells.md`: one row per target cell with state (done / gap / n/a + reason), based on code you read. Update it as you go; it is what the coordinator reads.
2. Close the gaps, most useful format first. Test first: fixture, round trip, third-party oracle, then the leaf.
3. Wire each leaf through: module mount, `import_stdio_kinds`/`export_stdio_kinds`, derived composition, the package manifests, then the editor command (file open and drop, format choice, English and German labels, a diagnostic for anything the format cannot hold).
4. Correct kinds lists that disagree with the code.
5. Run the tests of every crate you touched and record command and result in `cells.md`.

## How to work
- Use subagents: Sonnet 5.6 (`model: sonnet`) for implementation, Haiku 5.5 (`model: haiku`) for read-only search and small mechanical edits. Give each writer its own files. At most four at once: this machine has 16 GB.
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io` with its `🔀️exchange` and the editor's `🎮️commands/📤️media` is the reference shape for a complete artifact.
- Shared code that several packages need (codec features in `🗄️stdio`, framework effects) belongs to the `stdio` packages. If you need something there, message the coordinator or the owning session; if it is small and nobody holds a claim on it, do it yourself.
- Builds: `repo cargo --store=shared --configuration=prototype -- test -p <crate> --lib`, one at a time per package, wrapped as `repo capacity run --memory=1500 -- …` when it is long. A queue is normal; do other work meanwhile. The fleet refused jobs from this Mac on 2026-12-23 (`no-cut`): try `repo fleet run --on any …` now and then, and fall back to local.
- Never ask the user a question; decide and note the decision in `cells.md`.

## Limits
- No git command that changes the repository, no branches, no worktrees, no commits.
- Other people and agents edit this tree. Claim files before editing. Do not revert, delete or overwrite changes you did not make; merge with them. If a file you edited changed back, compare and merge again.
- Do not edit `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica` (its owners asked for that) or the `🎥️shooting` plugin (another session is working there).
- If disk runs low use `repo cache gc`. Stop only processes you started.
- Do not open, close or reopen tickets or goals. The coordinator owns this ticket.

## Report
End with: cells done (with the test that proves each), cells still open and why, failing tests, and shared issues you found. State plainly what was not run.

## Added 2026-12-23: one kinds list per artifact
The workflow engine connects artifacts by the lists each `ArtifactKindSpec` advertises (`🖥️host/🔀️workflow/🦀️.rs:75`), and most of those are separate hand-written copies in the schema or editor. Keep exactly one pair of constants per artifact, `<ARTIFACT>_IMPORT_STDIO_KINDS` and `<ARTIFACT>_EXPORT_STDIO_KINDS`, in the lowest crate both sides can use (normally the schema crate; `📐️cad` already does this). `import_stdio_kinds()`, `export_stdio_kinds()`, every `ArtifactKindSpec` and the editor's choices read them. Never advertise a kind without a working leaf.

`✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🟦️.ts` checks this for every artifact against `🧫️fixtures/🔣️.json`, the machine-readable target matrix. Run it with `repo test-file -- <that path>`. When you decide a cell is `n/a`, move it out of the row's `import`/`export` list into the row's `na` object as `"import dwg": "<reason>"`. Edit only your artifacts' rows, and keep the other rows as they are.

## Added 2026-12-23: search and build without choking this machine
- **Never search from the repo root.** At 21:38 the load was 47 on 10 cores, nearly all of it our own recursive `grep` over 1.3 million files. Search only inside the plugin folder you work on (or `🗄️stdio/🗿️artifacts/<format>`), at most one search at a time per agent, and at most two subagents at once. Pass this rule to every subagent.
- **Use the fleet for tests and checks.** This Mac's replica cut is valid for only 30 seconds every few minutes. `bash <ticket>/fleet-when-fresh.sh --on any --seconds=900 --language=en test-file <path>` waits for that moment and submits (also `cargo check <workspace>` in place of `test-file <path>`). The worker tests the replicated tree, so a file you just wrote may not be there yet: a "not found" or an old result means wait and resubmit, not that the code is wrong.
- Local builds still work but queue for a long time. Queue one, then keep writing.
- The `semio` gateway MCP was stopped in the package sessions to save memory (each copy holds about 210 MB and is charged 512 MB). The machine is short of real memory, mostly because of our own sessions, so local builds stay slow and the fleet is the main route. You do not need it; do not restart it.

## Added 2026-12-23, 21:45: after a usage limit
Several sessions and subagents were cut off by a usage limit at 21:40. A subagent that "finished" around then may have left partial edits. Check its files (every leaf mounted, declared and complete) before you build on them. Keep `cells.md` current so that a cut-off package can be picked up from the file alone.
The document and table audit is ready: `audits/documents-tables.md`.

## Added 2026-12-23, 21:50: see your remaining cells in 5 seconds
`python3 <ticket>/mesh-matrix.py | grep <artifact>` prints which target cells still lack a declaration or a mounted leaf. It needs no build. It reads source text only, so "complete" there means declared and mounted, not working: round-trip tests still have to pass.

**Correction, 21:55:** an earlier version said that leaves mounted under `🧪️tests` are unreachable. That was wrong. 107 crates under `🧪️tests` are production dependencies, for example `semio-s-artifact-flow-flow-tests`. `mesh-matrix.py` now follows the crate dependencies and reports a leaf only if no production crate reaches it. Do not move or rename crates just because of their folder.

## Added 2026-12-23, 21:50: the fleet helper now takes turns
Twenty simultaneous submissions made every worker lookup time out, so I stopped the waiting copies and rewrote `fleet-when-fresh.sh`. Only one submission from this machine looks for a worker at a time. If yours ended with exit 143, start it again, in the background.
- Turns are scarce (a few per replica turn). Submit one check per package that covers as many crates as possible, once a batch of edits is complete, not one job per file.
- The helper asks for 3000 MB of free memory on the worker. Pass `--headroom=<MB>` to change it.
- Do not submit the mesh check. The coordinator runs it; use `mesh-matrix.py` for your own cells.
- A foreground command is stopped after 10 minutes (exit 143), which is less than the local queue takes. Run queued local builds in the background too.

## Added 2026-12-23, 22:06: stale Cargo.lock files
A build stops with "cannot update the lock file … because --locked was passed" when a workspace's `Cargo.toml` gained a dependency but its `Cargo.lock` did not. This cost the lowpoly baseline 40 minutes, most of it in the queue.
- **Add all dependencies of your package in one go, early**, then message the coordinator with one line: "manifests ready: <workspaces>". The coordinator refreshes all locks together (`refresh-locks.sh`). Do not edit a `Cargo.lock` by hand and do not run that script yourself.
- Queue a build of a workspace only after its lock is refreshed.
- A fleet result "No such file" means that your new file has not reached that machine yet, not that the test failed.

## Added 2026-12-23, 22:12: finish first, spend less (from the user)
The usage limit stopped us twice. This overrides earlier advice about parallel work.
- **Finish one artifact before you start the next:** written, compiled, round trip and third-party check passed, noted in `cells.md`. Start no new formats while written ones are untested.
- **One subagent at a time**, or none when you can do the work yourself.
- Keep tool output short (`tail`, `cut`, exact paths) and do not reread whole files.
- Message the coordinator only for "manifests ready", "tests passed: …" or a real blocker. End your turn instead of polling.
- **Loss notices on job downloads** (written by io-media, not compiled yet): build the output with `ArtifactDownloadOutput::new(name, mime, enc, chunks)?.with_notices(vec_of_localized_strings)?`, language from `original.context.view_state.locale`, then `complete_download_original` as before. Struct literals need `notices`.
- **Locks:** do not resend "manifests ready" for a workspace you already reported. New test libraries are being downloaded first; the coordinator messages you once when your locks are in place.
- **"Network volume consent prompt":** seen so far only in runs from 21:47, when too many jobs were submitted at once. Report it only for a run started after 22:10, with its run id.
