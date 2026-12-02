STAGED, check pending (lander checks it, 15:40 rule); stage /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H390/stage

# H390 replica conflict reporting

Finding: the replica keeps a losing local edit in `.cache/f/lost/<hlc>/<path>` (`keepLost`) and emits only a local `overwritten` event; nothing reached the agent, the store or the other machines.

Stage (last-writer-wins unchanged, only visible now):
- new `🔁️replica/📣️conflicts` (schema, en/de texts, module, tests, JSON fixture, Python oracle): record = path, loser/winner origin, loser/winner sha256, winner hlc + operation, time; local ledger `.cache/f/conflicts.json`, published as `origins/<origin>/conflicts.json` (newest 1000, deduped by path+winner hlc+lost hash); lost bytes stored as blob by hash before the ledger; `retrievable` flag.
- `🔁️replica/🟦️.ts`: `keepLost` records via `noteConflict` (all 5 call sites pass the winning entry), new `conflict` event, `tendConflictsV1` retries publication in the 20 s tend. Also fixes a live typecheck error (`replayOwnTail(replica,work=>work(),...)` -> `(_,work)=>work()`) that failed the gate for this file.
- `⌨️command`: `repo replica conflicts [--json] [--loser o] [--ack] [--show sha --out file]`; bilingual notice in `status` and `touch` (the hook) until acked; `event.conflict` text in `run`.
- `🗜️compaction`: blob reclaim treats retrievable ledger hashes as referenced.
- README section "Lost edits are reported".

Proof: land check 2 (clone overlay): dangling-imports, limits, suite-law passed; my test file had one wrong expectation (7 vs 8 bytes, fixed); typecheck found the live error above (fixed). Re-check after the two fixes was queued but cancelled by the 15:40 rule; it never ran (typecheck of the fix and the fixed test are unproven).
Note: replica/🟦️.ts is at 3885/4000 lines (limits NEAR); split before the next feature.
Open: notice appears in replica commands (status/touch), not in every `repo` command; no global hook exists.
