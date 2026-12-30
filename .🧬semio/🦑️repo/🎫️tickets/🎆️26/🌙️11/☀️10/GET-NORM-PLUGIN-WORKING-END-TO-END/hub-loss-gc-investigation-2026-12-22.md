
## Replica, fleet and test runs (agent a78abc0ec974c6bad, read-only check, 22 Dec 05:2x CET)

Sources: `.cache/f/runs/*/run.json` and `output.log` (845 records exist for 20 Dec), this agent's transcript, `~/Library/Logs/semio-fleet-replica.log`. Times CET. A run record starts when the command is queued, not when the tests execute.

| loss | recorded replica test runs (any agent) covering it | were tests executing? |
|---|---|---|
| 20 Dec 20:34 | none | no (this agent's transcript starts 21 Dec 19:45) |
| 22 Dec 02:06:47 | `…3dtb9b` held-debug2.test.ts, this agent, 02:06:31–02:18:10 | no: it waited about 681 s for capacity; its 1 s of tests ran at 02:18:09 |
| 22 Dec 03:08:35 | none | no |
| 05:13:43 (retracted) | `…jyrmsp` full suite, 76 files, 05:05:22–05:16:01 | yes, from 05:05:38 |
| 05:16:28 rewrite | `…5ofr3u` git.ts, 05:16:25–05:18:14 | no: it never left the capacity queue (no `bun test` line, exit 143 when stopped) |

- This agent's recorded runs since 21 Dec 22:33 were all queued or executing outside both real loss times; one more queued run (01:48:50–02:05:15) never started.
- Reach of the tests: held-debug2 and held-ancestor find the live root from `import.meta.dir` and only run `git cat-file` / `rev-parse` there; worktrees, store and scratch git repositories are under the temporary directory and `afterAll` removes only those. held-debug2 as queued skips the one test that replays live blobs.
- `git.ts`: works in temporary worktrees (`cwd`), cleans only its temporary list. Latent hazard, not observed: its git environment is `{...process.env}`, so an inherited `GIT_DIR`/`GIT_WORK_TREE`/`GIT_INDEX_FILE` would redirect writes. None was set in this shell (only `GIT_EDITOR`). Not proven as a cause, so not changed.
- 05:16:28 identical-content rewrite of hub: writer unknown. The daemon logged 8 applied changes at 05:16:28 and nothing near 2,400. Of 4,268 hub entries changed at 05:16:28–33, the files are new inodes (birth 05:16); `Cargo.lock` and `Cargo.toml` had a metadata-only change. No agent command in the transcripts writes hub between 05:12 and 05:16:35. This agent's scratch script (05:16:16) only reads the repository (`git --no-optional-locks diff/ls-files/show`, a copy of the shared-worktree module into the scratchpad with symlinks to the rest) and writes under the scratchpad. Those symlinks pointed into the live tree; the copy is removed (links only, targets untouched).
- Running at that moment, not examined: `repo test-file …/required-nullable/…test.ts` (05:16:03–05:18:10) and a detached `bun -e rmSync …/.l/3f08/s/.retire-repo-6-27996-…` helper (seen 05:18:10).

### Linked scratch copies (agent a78abc0ec974c6bad, answer to the coordinator, CET)

My copy (`…/630522798485/scratchpad/base`), the only linked copy I ever made:
- 05:16:17–05:16:25 created and filled by `base.py`: `shutil.rmtree` (nothing existed), `os.symlink` for every entry beside the path to the shared-worktree module (all top folders except `.git` and `.cache`, `🌎️hub` among them), `shutil.copytree(symlinks=True)` of the module only, then `git show HEAD:<file>` written over the 36 changed files of that module (pathspec limited to the module; the directory chain down to it is real, not linked). No `rsync`, no `cp`, never reset.
- It had finished before the next step of the same command queued its test at 05:16:25.556, so it wrote nothing between 05:16:25 and :33, and it never wrote under `🌎️hub`. Hub files got new inodes; an `open(…,"wb")` write would have kept the inode.
- 05:20:41 removed with `rm -rf …/scratchpad/base` (no trailing slash: links removed, targets untouched).

Other linked copies (transcripts of all agents; they start at 21 Dec 19:41, so nothing is known for 20 Dec 20:34):
- Session 6ee810c5 (din16798): `…/124209372490/scratchpad/clone` (05:00), `clone-insp` (05:01), `clone4` (05:13:30, `cp -Rc` of `clone`) **still link the live `🌎️hub`** and every other top folder (`ln -s "$R"/*`). Its commands (`rsync -a --delete` into `clone4/<norm folders>`, `rm -rf clone4` without slash, `patch -p1` with no hub path, tests run inside the clone) do not target hub. One of them ran 05:16:08–05:16:37, over the rewrite window; I found no write to hub in it. The links are a standing hazard and should be replaced by real copies.
- 8abdaa2d links one norm test folder into its scratchpad (03:04), 0bc23d4b links `node_modules` (04:17–04:23). Neither is hub.
- 02:06:47: no link, delete or sync command that touches hub in the 15 minutes before. 03:08:35: the only hub commands are my own copies *from* hub into a backup folder (03:00, `rsync -a`/`cp -R`).

Result: the linked copies do not explain the 05:16:28 rewrite on the evidence here; writer still unknown.

## Cause found: source-snapshot lanes follow a link into the live tree (2026-12-22, 05:30)

Not gc and not the replica daemon.

### Chain
1. `🚉️land/🔣️.json` `overlay.links` listed `🌎️hub`. `landLinkWorkspaceV1` made `<lane>/🌎️hub -> <live>/🌎️hub` whenever the lane had no `🌎️hub`.
2. The snapshot closure also holds hub files (workspace roots are read from the Cargo manifests).
3. A later sync copied through the link (live files replaced by identical content, new inodes: the 05:16 rewrite).
4. A later cut without hub files removed them with `snapshotRemoveFileV1`, which followed the link: live deletion.

Hub and nothing else: it was the only tracked source both linked and in the closure. `.🧬semio` and `.nx` are linked too, but no lane manifest holds a path below them (top folders of all four manifests checked), and every removal is now guarded.

### Proof
Temporary repository, production `snapshotCaptureV1`, three cuts (hub out, in, out): step 2 changed the live inodes, step 3 deleted both live files.

### What is not established
Which command performed each of the three historic losses: the run records do not name the lane paths touched. The mechanism matches the symptoms; the attribution per time is inference.

### Fix (TypeScript, live and promoted on this machine at 05:25)
- `snapshotOwnPathV1`: refuses a path outside the lane and unlinks, never follows, a link standing where the lane needs a folder. Used by remove, copy, converged copy, seeded and refreshed links, output removal.
- `snapshotThawLinksV1` unlinks a top link that stands where the closure holds a workspace root.
- `🌎️hub` left `overlay.links` and joined `overlay.roots` and the snapshot roots, so landing clones it privately (keeping it in the closure is required: hub is a workspace member). `readLandPolicyV1` refuses a policy that links a source root. A stage overlay that still holds such a link unlinks it before cloning.
- Law `📸️snapshot/🧪️tests/🔗️linked-parent` (3 pass): live files keep bytes and inodes.
- Rust: the batch copy already goes through physical roots; vector added as `hub-loss-rust-vector.patch` (not compiled). The Rust binary creates no lane links and removes no lane files, so the frozen binary does not carry the fault.

### Tests
snapshot 53/53, advance 53/53, overlay, stage-run and slots suites pass. `🚉️land/🧪️tests/🟦️.ts` 79/81: the two failures are about reached JSON imports (not compared with a baseline).

### Still exposed
Processes that loaded the old code before the promote, and other machines. Old code links hub only into a lane or stage that lacks `🌎️hub`. Watch: `find ~/.l -maxdepth 4 -name '🌎️hub' -type l`.

The 05:16:28 writer: lane `repo-5` held the hub link and was synced then (its lane record says `verifiedAtMs` 1797912994701 = 05:16:34, its receipt 3486 files copied). This matches the rewrite; it was the lane of a run active at that moment.

## Leftovers (2026-12-22, 05:35)
- Old stage overlays and lanes: `landUnlinkForeignV1` unlinks every top folder link the policy does not declare, at each overlay build and workspace binding (never following it). The change sync already replaces a link it meets. No hub link exists under `~/.l` now. Law extended, 4 pass.
- The two failing land tests (reached JSON imports) fail the same way with the HEAD versions of the changed land and snapshot files (preload override, no file touched), so this change did not cause them. Left as they are.

## The two older land failures (reached JSON imports)
Cause: no undeclared import and no wrong gate rule. Missing JSON files were split into their own check (`landMissingJsonFilesV1`, text `dangling.json-file`), and two tests in `🚉️land/🧪️tests/🟦️.ts` still asked the key check (`landJsonReachV1`) and the key text (`dangling.json`, "does not hold"), which is wrong for a missing file. The stale calls were updated to the split function and text; gate code and vectors unchanged. Land suite 81/0.
