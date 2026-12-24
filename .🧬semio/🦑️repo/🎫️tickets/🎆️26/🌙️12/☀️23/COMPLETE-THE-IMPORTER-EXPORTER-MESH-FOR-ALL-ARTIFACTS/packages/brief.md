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
- **After every Cargo.toml edit** run both, from the repository root: `python3 <this ticket>/duplicate-keys.py` (a table or key declared twice) and `python3 <ticket 26/09/16/SHOOTING-PLUGIN-END-TO-END>/dangling-crates.py` (missing crates). Check that an entry is not there yet before adding it. One broken manifest stops every lock refresh and other sessions' builds. Until the Shooting session reports its component built, change a manifest only when a compile error requires it.
- **Overwritten files:** g1-m17 also edits `🚪️io` folders (adds `📇️routes` and `🔀️hubs`), and older versions from other machines have replaced some of our files. Before you build a package, run `python3 <this ticket>/merge-lost-edits.py 6` (dry run) and merge your own package's CONFLICT and large MERGE rows by hand. Keep the other machine's additions.
- **Local builds:** always `repo capacity run --memory=1500 -- repo cargo …`: one wait instead of one per compiler unit. One build per session.
- **"Function or file does not exist" in code you did not touch:** first check whether this Mac missed a newer published version: `python3 <this ticket>/catch-up.py 8` lists such files, `--apply` writes them. Files edited here are never overwritten. Run at 00:25: 46 files applied, including the two that broke `semio-os-io`.
- **Energy:** g1-m18 and g1-m15 publish `⚡️idf` import, export and round-trip tests in `🔋️energy … 🚪️io` since 00:00. Merge with them, do not write a second version.

## Added 2026-12-24, 01:05: locks are in place, how to build now
- All plugin and stdio locks are refreshed, except: BIM model and the animate, shooting and note bridges (a last pass is coming), and the hub and root locks, held for the Shooting session's build. Do not change those two.
- **Local builds only when the coordinator gave you a local turn.** Everyone else: one submission at a time through `fleet-when-fresh.sh`, in the background, then end your turn. "No such file" on a worker means your files have not replicated yet; submit again later.
- After a manifest change, run both manifest checks and send "manifests ready: <workspaces>" once.
- DWG has a third-party check: the crate `acadrust` 0.5 reads and writes DWG and DXF.
- **Cause of the overwrites:** g1-server republishes old copies of about 200 files every hour (reported, blocker g1-m21-383). When a manifest of yours loses entries, run `python3 <this ticket>/repair-manifests.py`. Do not blame or revert another session's work.

## Added 2026-12-24, 01:25: fleet only
- **No Rust builds on this Mac** until the Shooting component is built. Stop queued ones. All tests go to the fleet.
- **Why workers said "No such file" or could not name the crate of a test:** 347 of our new files were never published. They are going out now. Before you submit, check from the repository root that `python3 <this ticket>/publish-backlog.py` shows few "never published" files; with `--touch` it makes the replica look again.
- `test-file` needs the test's `mod` line published too. If it still cannot name the crate, submit `cargo check <workspace>` and tell the coordinator.
- **Do not run** `fast-forward-sources.py` or `place-missing-sources.py` from the Shooting ticket: the first set files back to old versions between 00:21 and 00:35 (being restored by its author). If you edited files after 00:21, check that your changes are still there.

## Added 2026-12-24, 02:20: files that nothing mounts
- `python3 <this ticket>/orphans.py <part of a path>` lists import/export files that no `#[path]` includes, so they never compile and tests stay silent about them. "`<file>` is a Rust module the crate(s) …" from `test-file` means the same.
- Usual cause: g1-m17's version of `🚪️io/🦀️.rs` (with `📇️routes`, `🌉️hubs`, `🧿️semio` hub leaves) and ours replaced each other, and one set of mount lines was lost. Keep **both**: mount our leaves and theirs, and register both without duplicates.
- **Done** now also requires: `orphans.py` lists nothing for your artifacts, except old files you name with a reason in `cells.md`.

## Added 2026-12-24, 02:30: why the fleet refused, and what changed
- `fleet-turns.py` now goes through g1-m16, m11, m15, m20, m10 and m07 instead of `any`, which kept choosing the absent g1-m13, and it retries refusals for 60 minutes. **Submit again once; do not ask for a local turn.** A submission started before 02:20 still runs the old helper: stop it and submit again.
- Workers built from old manifests: this Mac had never noticed about 120 of our edits (semio's Cargo.toml among them). A background job now makes it publish them every seven minutes. "Cargo.lock cannot be refreshed: … serde" on a worker came from that.
- `test-file` answers "is a Rust module the crate(s) …" or "Could not verify a Cargo test target" for a unit test file that the tool cannot trace to its crate. Submit the crate's own main test file that `repo test-file --dry-run -- <file>` accepts (it runs the whole library's tests), or `cargo check <workspace>`.
- First proof: vcs table import and export passed on the fleet (CSV and XLSX round trips and TSV export, each checked with a third-party reader).

## Added 2026-12-24, 03:08: fleet helper picks free machines
- `fleet-turns.py` now reads the live fleet view, prefers free machines and skips those that refused in the last ten minutes. Three submissions can look at once.
- If your submission ended with exit 143 at about 03:09, the coordinator stopped it because it ran the old helper. Start the same command again.
