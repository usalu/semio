# 🚧 Brief: Clear Workfleet Blockers (wave 1208a)

Coordinator: main chat (Opus). Ticket folder: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/CLEAR-WORKFLEET-BLOCKERS`.

## Rules for every lane
- Follow CLAUDE.md. Shared live worktree replicated to the fleet: re-read before edit, never any modifying git command, no worktrees.
- Do NOT open/close/reopen tickets; the coordinator owns this ticket. Fleet REPAIR-* tickets are closed by the fleet job itself, never by you.
- Build/check only through `repo` (MCP `mcp__repo__cargo` with store=shared configuration=prototype, or `repo cargo --store=shared --configuration=prototype -- check ...`). Never start cargo/nx/bazel directly. Foreground commands only (background children die). macOS has no `timeout`.
- No sub-agents. Prefer narrow `-p <crate>` checks, `--jobs` small; fleet load is high.
- Scratch/logs only under this ticket's `🗑️generated/<lane>/`. Never delete `🗑️generated` itself or others' files.
- Write your result to `result-<lane>.md` in this ticket folder (what failed, root cause, files changed, verification command + outcome). Keep fixes clean, no compat shims, no legacy.
- Others edit the same files concurrently: if a file changed under you, re-read and adapt; don't stop.
- Report every blocker, workaround or friction the moment it costs you time, in parallel to your work, with the long-term fix you suggest: MCP `blocker_report` / `repo blocker report` (skill `.agents/skills/blockers/SKILL.md`); confirm a listed one with `blocker_confirm`, resolve it with `blocker_resolve` when your fix lands. The coordinator triages the ranked `repo://blockers` / `repo blocker list` instead of reading free-text lines here. If your installed `repo` does not know `blocker` yet, run the same command through the TypeScript entry with identical flags: `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📦️packages/🟦️typescript/📜️script.ts report --severity=… --category=… --summary=… --suggestion=… --suggestion-kind=… --scope=…`.

## Evidence sources
- `repo fleet status --lang=en` (summary), `--section=health`, `--origin=<id>`.
- Worker readiness logs: `/Users/Shared/semio-store/v1/origins/<origin>/ready.json`, `ready-log-<stage>-failed.txt`, `service-failure-*.txt`.
- Repair ticket list: `repair-tickets.md` in this folder (each ticket has `first-errors.md` + `compile-health.json` with the reproduce command).
