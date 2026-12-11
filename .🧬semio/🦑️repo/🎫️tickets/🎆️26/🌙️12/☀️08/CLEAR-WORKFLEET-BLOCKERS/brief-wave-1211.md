# 🧭 Wave 2026-12-11 Midday Brief (Coordinator: Main Chat, Opus)

Ticket: `26/12/08/CLEAR-WORKFLEET-BLOCKERS` (open, owned by the coordinator). Read the tail of `coordination.md` and the previous `result-*.md` of your area first.

## State At 12:55 (12/11)
- Last install: generation f8b89ec0b6f3 (flight 32, 09:59), daemon restarted. Pending INSTALL REQUESTs after that: SW 10:00 (reassertHead), GP15 (host log), CB2 promotions.
- `repo fleet status`: 0 of 18 workers ready. 4 present (m03, m05, m11, m17 working), 7 silent, 7 offline.
- Worker faults: m06/m17 `launcher/🚪️shims/🟨️.mjs` missing (exists on g1-server, replica lag); m11 `semio-framework-replica-engine` compile errors; m19 `semio-framework-repo-cli` compile error; m07 `Unowned Cargo compiler configuration flag`; m02 vitest/config pulled into the launcher closure via host-capacity → snapshot → frozen/used → test-file/vitest; m10 EACCES lstat `◻️2d/.../Cargo.toml`; m14 `Repository runtime registry handoff refused`; m03 tool dispatch exit 1 + replica catching up.
- Disk: m16 0.5 GiB free, m08 4.3 GiB, m11 5.8 GiB, m17 7.9 GiB (+12 GiB swap).
- Health rows broken at OPS1c: replica-git heal.rs `made`, repo-cache-status `anchor::identity`, repo-cargo-generated-sources tests arity, repo-command-release `capture`, repo-land-status `directory` private, repo-launcher-workspaces `same_file`, infinite-dag `OriginalNativeRefusalReceipt`, os-flow-wasm `FlowSession` private; wfc tests + root wasm checks time out at 2400 s.
- Host g1-server: load ~28 on 10 cores, 160 GiB free, 32 GiB RAM.

## Rules For Every Lane Agent
- Follow /Users/ueli/Documents/semio/CLAUDE.md. Shared live worktree replicated to the fleet: re-read before edit, never any modifying git command, no worktrees.
- Do NOT open/close/reopen tickets or goals. Never delete `🗑️generated/` or other lanes' files; scratch only under `🗑️generated/<lane>/`.
- Build/test only through `repo` (MCP tools or `SEMIO_LANGUAGE=en repo ...`), e.g. `repo cargo --store=shared --configuration=prototype -- check -p <crate>`. Never start cargo/nx/bazel directly. Foreground only, one cargo at a time, narrow `-p`. No sub-agents. macOS has no `timeout`.
- Never `repo dashboard`, never `sudo`. Kill only processes you started (the HOST lane may kill verified zombies/orphans).
- Edits must be compile-atomic (no half-edits left in the tree); clean long-term fixes, no shims/legacy/compat.
- Verify by running; say explicitly if something is written but not run.
- Need an install (native repo binary / daemon code)? Append an `INSTALL REQUEST (<lane>)` line to `coordination.md`; the INSTALL lane flies it.
- Finish with `result-<lane>.md` (Done / Verified-by / Not done) and append ONE short line to `coordination.md` under "## Wave 12/11 Midday".
- RULE: run builds/tests in the FOREGROUND only (Bash timeout up to 600000 ms or repo MCP tools). Never run_in_background or Monitor: background children die when a lane turn ends. Never stop to wait.
