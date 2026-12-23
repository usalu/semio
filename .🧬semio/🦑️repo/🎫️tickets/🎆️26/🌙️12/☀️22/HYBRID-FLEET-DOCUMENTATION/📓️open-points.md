# Open points after the documentation update (2026-12-22)

The model itself is in [`📓️hybrid-model.md`](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📓️hybrid-model.md), with the table of gaps between goal and code.

## Settled contradictions

| Contradiction | Settled as |
|---|---|
| "`.git` is never shared" (repo README, `merging` skill) against runbook and code | The code is right: `HEAD`, `packed-refs`, `refs` (not `refs/codex`, `refs/copilot`) and `objects` are shared. `AGENTS.md` still says otherwise, see the [proposal](📓️agents-md-proposal.md) |
| "within about a second" against more than 30 minutes | Publishing takes about a second; applying depends on the backlog |
| "Workers have no git, nothing to commit" (skills) | A commit on a worker would be replicated; that is the reason not to do it |
| "Last writer wins" without exceptions | Normally; line merges and held outdated writes are exceptions |
| Runbook: every replica checks its edits | Only the TypeScript daemon; the native one has no such code |
| `scanSeconds` 900 in the repo README | 90, as in the topology file |
| Fleet "has never run"; `repo session` "staged" | In use by group g1; the command exists |

## Likely cause of today's incident

`set_verdict` stops protecting a set once it is older than 900 s. g1-m15 had files waiting for more than 30 minutes, so their sets were released and applied file by file. That fits a manifest arriving long before its file.

Supporting observation: the last set this Mac applied (`.cache/f/sets/ledger.jsonl`) was published at 07:29:48 and applied at 07:44:19, 14.5 minutes later. By 09:06 no other had followed. I did not trace the files of the incident, so this is an inference. The alternative is that their author saved them more than one publish pass apart.

`sync-backlog-1222.patch` speeds up applying but doesn't touch the 15-minute limit.

## Texts in source code that need a change

Not edited: they are compiled into `repo`, or change its build inputs, and no build may start now.

1. `🔌️mcp/🗄️repository/🦀️.rs:401`, server instructions. Add in English: `Before your first edit read 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📓️hybrid-model.md: changes that only work together are staged and landed as one set (land, stage_lock), small independent changes are saved directly.` And in German: `Vor der ersten Änderung 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📓️hybrid-model.md lesen: Änderungen, die nur gemeinsam funktionieren, werden vorbereitet und als ein Paket gelandet (land, stage_lock), kleine unabhängige Änderungen direkt gespeichert.`
2. `🔁️replica/📖️texts/🔣️.json`, `status.health.finding`. It recommends `repo replica confirm` for every kind of finding, also for `stale-base-write` and `stale-put-held`, where nothing was deleted. Proposal: the current sentence only for the delete findings; for the others `Held change ({kind}, {origin}, {count}): nothing was deleted and nothing needs confirming; see health.json.` / `Zurückgehaltene Änderung ({kind}, {origin}, {count}): Es wurde nichts gelöscht und nichts ist zu bestätigen; siehe health.json.`
3. Notes of `repo land --help` (`📚️library/🏗️build/⚙️operations/🔣️catalog.json` and its generated copies). Add: `More than 256 files travel to other machines without the protection of one set.` / `Mehr als 256 Dateien reisen ohne den Schutz eines gemeinsamen Pakets zu anderen Maschinen.`

## Not checked

- Nothing was built or run except read-only `repo` commands. The set rules come from the source and the local ledger, not from a two-machine test.
- The runbook has more than 1,300 lines. I corrected the parts about how changes travel and what is shared, not every measured value or every command table. Some commands it lists (`touch`, `fleet`, `edit-health`, `park`) exist only in the TypeScript script, not in `repo replica`.
- The other rows marked "staged" in the repo README (`repo units`, `repo bench`, `repo remote-cache`, …) also look outdated, since those commands exist.
- `coordination.md` in the root is a status line of another worker, not documentation. Left alone.
