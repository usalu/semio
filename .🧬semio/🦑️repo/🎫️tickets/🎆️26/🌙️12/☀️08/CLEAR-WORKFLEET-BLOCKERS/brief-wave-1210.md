# 🧭 Wave 2026-12-10 Brief (Coordinator: Main Chat)

Ticket: `26/12/08/CLEAR-WORKFLEET-BLOCKERS` (open). Read `coordination.md` (tail) and your lane's previous `result-*.md` first.

## State At 03:40 (12/10)
- Generation 4ed53ae9a64d installed; `repo cargo` works (one cargo per lane, via capacity queue).
- Host g1-server: load ~40-47 on 10 cores, 111 GiB free on data volume, mds_stores/fseventsd active.
- Fleet: 11/18 workers present; m01/m04/m19/m13 offline (physical, skip). Workers m02/m07/m10/m11/m15/m18/m12 loop in stage `repo-mcp` (67/64/69/175/58 attempts).
- Replica backlog ~1.4 M events behind on every worker (bound 2000), source vcs 60%.
- Remote cache refused 15k/15 min on m02, 3.6k on m15; offload fleet=0 (reasons local-slot, cheap, unmapped-path 3566, pin-failed 676, infrastructure 2621).
- Health rows: 8 root-workspace crates broken at revision OPS1c (replica-git heal.rs `made`, repo-cache-status `anchor::identity`, repo-cargo-generated-sources tests arity, repo-command-release `capture`, repo-land-status `directory` private, repo-launcher-workspaces `same_file`, infinite-dag `OriginalNativeRefusalReceipt`, os-flow-wasm `FlowSession` private).

## Rules For Every Lane Agent
- Follow /Users/ueli/Documents/semio/CLAUDE.md. Shared live worktree: re-read before edit, no git mutations, no worktrees.
- Do NOT open/close/reopen tickets or goals. Do NOT delete `🗑️generated/` or other lanes' files. Your scratch goes to `🗑️generated/<lane>/`.
- Build/test only via `repo` (MCP tools or `repo` CLI with `SEMIO_LANGUAGE=en`). Foreground, one cargo at a time. No sub-agents.
- Never `repo dashboard`. Never `sudo`. Kill only processes you started.
- Verify by running; "written, not run" must be stated explicitly.
- Finish with `result-<lane>.md` in the ticket folder (Done / Verified-by / Not done) and append ONE short line to `coordination.md` under "## Wave 12/10".
