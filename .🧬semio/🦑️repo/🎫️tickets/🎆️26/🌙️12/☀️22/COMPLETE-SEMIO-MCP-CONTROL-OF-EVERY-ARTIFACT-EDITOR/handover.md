# 🤝️ Handover of 2026-12-23 02:39

HANDOVER: complete semio MCP control of every artifact editor (halted by the user 2026-12-23 02:39)

## Goal (user's words, condensed)
Every artifact editor must work with the semio MCP server: all UI information (windows, selection, ...), all artifact state (snapshots), all lazily inferred information (read-only computations), and all history, readable and changeable. "Everything must be 100% readable, controllable by the semio mcp server."
The user also asked for: Opus 5.6 medium as coordinator, several Sonnet 5.6 medium agents for medium/complex tasks, Haiku 5.5 medium for exploration and simple tasks; child sessions for large tasks that can use their own fleet of agents; if the shared fleet mechanism fails, native tools; act autonomously, never idle; clean up old caches or zombie processes if disk is low; fix unrelated fundamental issues too; work alongside other agents on the same files.
CLAUDE.md applies: no git command that changes repo or worktree, no worktrees, never commit, don't edit AGENTS.md, work in the ticket, real fixes instead of patches.

## Places
cd /Users/ueli/Documents/semio
T=$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)   # ticket COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR, open
S="$T/🗑️generated/shared"                                          # logs
Reports: report-A..I.md, report-shells.md, coverage-audit.md, contract.md. Changed paths: kept-files.txt, touched-files.txt. editor-roster.json = 48 editor plugins, 100 editor kinds.
MCP crates: 🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp

## Why builds use a copy
The live tree does not compile: other machines publish edits without the new files they mount, and old versions overwrite newer ones. This machine has published nothing since 2026-12-22 05:57 (its replica is "unsealed"; that gate and the replica belong to session 938be06a-stuck-replica, not changed).
Build copy: .cache/native-mcp/src = other machines' state of 2026-12-22 14:55 + our edits. Real fixes go into the live tree AND by cp into the copy. Copy-only versions: python3 "$T/pin.py" then|live <path> (stored in overlay-by-hand/).
Refresh (about 10 min, no build running): python3 "$T/as-of.py" "2026-12-22 14:55"; python3 "$T/overlay.py"; python3 "$T/freeze.py". Last full refresh about 21:43; later fixes were copied by hand. wfc and fem are exempt from the 14:55 cut, so a refresh pulls in other machines' newer wfc/fem edits.
Version tools: history-of.py, seams.py, batch-losses.py, merge-lost.py, by-hand.py. Overwritten files are kept in .cache/f/lost/.
Builds: NATIVE_FIRST=1 NATIVE_MEMORY=3700 sh "$T/native-cargo.sh" <cargo args> (one at a time, shared queue). start-round.sh <round> <parts> ends any running build first. errors.py / panics.py <log> summarise logs, watch.sh follows a round.

## Stopped and restartable
Both guards that restore our overwritten edits. Before restarting, check for overwrites since 02:37 (S/local-edits, .cache/f/lost):
  python3 -u "$T/keep-edits.py" --since 1797989800   (crashed once with InterruptedError; run it in a restart loop)
  python3 -u "$T/keep-local-edits.py"
Child sessions, idle, resumable with SendMessage:
  store-history local_a485c477-f432-4f16-97cc-5b2d6d242f04
  editors-live  local_83044d08-42e2-4215-83a6-fb760dbb9a3b
  shells-hub    local_8f3c2614-091f-4509-b9fe-4cb666e3f6d3

## Verified state
- Source for all 37 MCP tools is written. The connected semio server is an old build with 29 tools; missing: view_get, view_apply, artifact_state, history_get, history_apply, conflict_resolve, ui_state, ui_command.
- Plugin check round 53 (without bim): 2,034 crates checked, 14 failed: architect panels, fem 2d editor, forms archive codecs, layout mutations, norm din16798 checks + zones-evidence, din4108 editor, en1998 mutations, iso16757 editor, raster editor panels + host, vcs tests, wfc 2d v1, wfc 3d. All have fixes in the copy, not recompiled. bim has never been compiled.
- Core tests round 54: 858 passed, 73 failed, 5 ignored (native-54-core.log). semio-os-mcp was left out because its tests did not compile; fixed since. Its rerun (round 56) was stopped while compiling, so there is no result.
- No editor has been tested live with the new code. No plugin model has been built. No shell has been controlled live.
- TypeScript (shells-hub): AgentBridge 109 pass, shell state and dialogs 110, artifact routes and hub actor 54, MCP black-box 112. 12 files fail on unpublished modules.

## Unfinished work
1. Store: 20 failures in semio-os-store-tests-03. 8 traced to an outdated test helper; fixed with `invoked_turn` in 5 test files (live + copy), never compiled. The other 12, including 4 endless loops, are unexplained; retiring a folded batch item (⚙️engine/🧳️bundle/🦀️.rs:223) with too small memory grants is suspected, unproven. A temporary probe is in that file in the COPY only; remove it. Run the test binary with a time limit.
2. History on load: loading a document discards earlier checkpoints. Fix staged in staged-load-history/ (steps.md, apply.py 1-4 [--check]; apply-copy.py for the copy). Nothing applied or compiled. A suspended member export refuses the load with document.load.history-suspended: test with documents that have children. Cargo.lock changes.
3. Plugin runtime failures of round 54 (plugin-tests-12, -12-2, extension, host, host-wake, post-turn-relay): triage was just starting. Ours to fix first: agent_lane_preview_tests, documentless_identity_abi::draft_read_and_view_lane_apply..., missing host-async import host-request-completion-ack, reactor turn future too large. Channel archive and inference failures are attributed to their authors' unfinished rework (report-A.md). Descriptor freshness stays red until plugins are rebuilt.
4. Editors: recompile (aggregate-without-bim/Cargo.toml, then aggregate/Cargo.toml in the copy), build the gateway, then native-models.mjs local stdio-media, local note, then all; then all-editors.mjs (report-G.md, report-H.md). editors-queue.sh does the first part. App channel is 26, committed descriptors still say 25. Local models are for tests only.
5. Official models (native-models.mjs publish) are blocked: needs a case-sensitive compiler lane from `repo tools setup all`, which per report-H also removes the compiler store .cache/b/r, downloads tools and can take up to 15.9 GB. Not run. `repo` inside the copy started reinstalling the host's repo from there, so publish was not used.
6. Shells and hub: hub check, wgpu tests and wasm32 check never ran; hub/wgpu fixes uncompiled. 🖼️media-clipboard/🧭️route/🟦️.ts was never published (importer last published by g1-m10). React playground needs plugin modules, engine wasm and an activation receipt that are missing here. The native wgpu binary cannot receive a gateway connection; the browser build can. The dev server's last start exited with code 1, cause unknown. serve-note.mjs calls serve-copy.ts, which was never written; react-page/ and page.mjs never ran; .claude/launch.json has an added note-react-agent entry.
7. Schema mirrors: MCP mirrors regenerated; manifest and ui-contract mirrors edited by hand; three tree fields missing (report-shells.md).
8. Bookkeeping: native-models.mjs, editors-queue.sh, react-page/, page.mjs are not in kept-files.txt; report-store.md and report-editors.md do not exist.
9. At the end: run on the live tree once the fleet has published its files, rebuild and reconnect the semio server, write the final report, delete 🗑️generated and .cache/native-mcp, ticket_close with all touched files.

## Machine
M4, 16 GB, 19 GB disk free at the halt; native-cargo.sh stops builds below 6 GB. The memory guard cancelled round 52 when it used 3.4 GB of a 3 GB grant, hence NATIVE_MEMORY=3700. From about 23:45 to 02:25 all access to the project folder hung; an unanswered macOS permission prompt is likely but unproven.

## For the final report to the user
- In the copy only, din4108 loses its sliced zones-none evaluation with own progress/cancel; fem lacks ToolRun analysis, 3D surface export frames, 3D geometry import and mesh quality reports; fem 3D live adaptive is refused. The authors' framework parts are unpublished.
- Norm: temperatures in en1993/1994/1999 are now kelvin, which shifts reported utilisations (e.g. 0.83 to 0.88) though no pass/fail changed; din16798 and vdi3805 still mix in °C. The din18599 photovoltaic mode was merged back: confirm it was not removed on purpose. Unconfirmed older doubts are in report-D.md (EN 1997 factors, EN 1992 annex values, EN 1999 combination, DIN 4108).
- wfc restrict mutations use the verb `set`, because `restrict` is not an approved verb. ui_command callers must pass omitted nullable fields as null. Clipboard actions need artifacts.read/write and never touch the system clipboard.
- fem modelling assumptions, wfc design choices and known limits: report-F.md, report-C.md, report-A.md, report-B.md.


## Resumed 2026-12-23 03:00
The user restarted the goal. Both guards run again. Memory grants above about 2900 MB are not admitted on this host: use NATIVE_MEMORY=2600. Builds share one queue (`native-cargo.sh`), so run `cargo check`/parse checks first and one test build per question.

## Build rules (coordinator, 2026-12-23 04:37)
- Never use `repo run`, `repo test` or other graph commands here: planning the graph reserves 6.4 GB and stops every build. Test TypeScript with `repo test-file <path>` or Bun in the copy; Rust only through native-cargo.sh.
- Copy multi-crate changes into the build copy only between builds (.cache/native-mcp/running is empty), all files at once.
- No local compile probes outside the queue. Batch test packages.

## For the user's decision (collected 2026-12-23)
- Replication on g1-m14 never finishes its re-check (blocker g1-m14-487); a source fix is being written, but the running service only changes with a new native, and the `native` stage is held for the whole fleet (`✋️holds/🔣️holds.json`). Whether that hold is lifted is the user's decision (2026-12-23 17:25).
- Approvals: the gateway asks a human before every agent action that deletes, removes, clears, replaces or resets, also when it can be undone. contract.md asks only for discarding a conflicting change, removing or quarantining a plugin and replacing a whole document. Kept strict; numbers per verb in report-editors.md.
- Same-user trust boundary of the bridge offer (report-security.md): while no shell is attached, any program of the same OS user can read the offer; a browser shell's dev server gives it to any local account.
- (11:58) test-each.py gives the build turn back as soon as its binaries are built; the tests run beside the next build. So a script must not change the build copy after test-each.py returns: undo probes in a new --hold turn, or do it before the tests start.
- Decision 2026-12-23 12:34: saved documents additionally hold their current head snapshot (a verified cache of the history); opening no longer replays all edits. Owner: store agent. The full plugin wave waits for this, the decode fix, the light revision query and the refused-command answer.
- Decision 2026-12-23 12:33: guest jobs on the open document get one general driver (undo, checkpoints and editor commands); design in report-jobs.md.
- (12:52) Test sets: gateway and plugin models are used only as a matching pair from one state of the copy, .cache/native-mcp/sets/<n>/ (release manager: reliability agent). A change that needs guest and gateway goes into the copy only when both halves compile; nobody edits shared guest or gateway code in the copy between the gateway build and the note build of a set.
