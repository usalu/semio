# Atomic change sets: design for the install after this one

Approved by the parent session on 2026-12-20 for the install after the current one, with the additions below already included.

Goal: a worker never loads half a change. A change lands completely or not at all, and only if what it touches still loads. This replaces the rule "at most 5 files close together".

## What exists (read in the code on 2026-12-20)

- Journal events carry `set: {id, size}`. In the last 24 hours 234,448 of 238,880 events belonged to one of 3,456 sets: 2,117 sets of up to 5 files, 391 of 6 to 40, 121 of 41 to 200 and 827 larger ones. Most of the volume was m04's republishing.
- The follower applies a set whose members are all ready with one atomic swap (`🛬️engine-follow/🧳️sets`, twin `🧳️change-sets/🚦️gate`). Policy `SetPolicy`: 2 to 256 members, at most 64 MiB, 60 s waiting before escalation, 300 s until an incomplete set is abandoned, 900 s horizon.
- `SetGateRecord`: an external gate can release (`pass`) or hold (`veto`) a set. Nothing in the fleet requires it today, as far as I found.
- The engine holds a lost export and releases it when the importer is fixed (scenario `a_lost_export_is_held_and_an_importer_fixed_on_disk_releases_it`).

## Gaps

1. A set is what the publisher's scan saw together, not what belongs together. A slow landing becomes several sets, unrelated edits become one.
2. After the 900 s horizon the members are applied one by one: the half change that the set was meant to prevent.
3. A conflicting member leaves the set and is applied alone.
4. A set over 256 members or 64 MiB has no atomic form.
5. Imports are checked for lost exports, not for the whole result: missing files, schemas that code reads, Rust modules.
6. The author learns nothing when a set is held elsewhere.

## Design

**1. The author closes a set.** `repo change begin <name>` and `repo change commit` (both also as MCP tools). Between them the replica collects the writes of this session and publishes nothing of them; `commit` publishes them as one set with a declared member list (path, digest, base). Without `begin`, the scan groups as today, so nobody has to change their habits. An open change is visible in `replica status`. After `openLimitSeconds` (900, in `SetPolicy`) it is published with a notice if it passes the check. If it fails, it stays back: the author gets the reason, and `fleet status` shows that the change is held, by whom and since when. Time alone never publishes a change that does not load. Reads of the files by the author are not affected.

**2. The set is checked before it is published.** A closed check runs on the publisher against tree plus set: relative imports and named exports resolve, JSON parses, schemas compile, `mod` lines have files. It reads only members and the files that import them, so it takes seconds, shows progress and can be cancelled. A failure blocks the commit and names file, line and missing name; `--unfinished` publishes nothing but keeps the set open.

**3. The follower never splits a set.** The horizon no longer releases members singly. A set that is incomplete, conflicting or failing the check as a whole stays out, and the worker keeps the last consistent state of exactly these paths. All other paths continue. A conflicting member is merged or becomes a conflict (variant A of 2026-12-20) before the swap; the set then lands complete with the winning versions, if the result passes the same check. This also holds for a returning worker: if the fleet's version wins for one file, the rest of its set must still load with that version; otherwise the whole set becomes a conflict, and its bytes stay in the conflict ledger and the shared store.

**4. Waiting is bounded and visible.** A held set raises a finding at the publisher and in `fleet status` after 60 s: which set, which member, why. After 300 s the publisher re-sends missing members. Nothing waits silently, and a held set never blocks unrelated paths. A later complete set with a newer version of the held files replaces the held set. A set that still cannot land after a limit (policy) is reported as a blocker with its cause: missing blob, conflict or failed check. It never holds its files back silently or forever.

**5. Large sets.** Above 256 members the set is staged completely in a side folder, then swapped folder by folder under a marker that makes sidecars and boot wait for the end. An interrupted swap is finished or rolled back at the next start.

**6. Readers see one state.** Sidecars and builds that reload on changed code reload after the swap, not per file. Builds read the snapshot they started from, as today.

## Schema first

`ChangeSet` (id, name, author origin, members with path, digest and base, createdMs), `ChangeSetCheck` (verdict, findings), `ChangeSetHold` (set, member, reason, sinceMs), all with EN and DE texts. `SetPolicy` loses the release at the horizon.

## Tests (language-agnostic vectors, oracle, JS and Rust)

- Importer arrives before the definition: nothing of the set is visible until both are there.
- One member never arrives: the set stays out, other paths go on, the finding names the member.
- A set that breaks an import is refused at the publisher and, if it arrives anyway, held by the follower.
- A member conflicts: merge, author wins, fleet stays; each time all or nothing.
- The worker is killed at every step of the swap: the next start shows the old or the new state, never a mixture.
- 38, 256 and 2,000 members on a slow store; no stall of unrelated paths (the incident of 17:41).
- The publisher goes offline halfway through a set; two sets overlap; a worker is far behind and receives many sets at once.
- A held set is replaced by a later complete set; one that is never replaced becomes a blocker with its cause.
- An open change reaches its limit, once passing and once failing the check.
- A returning worker's set in which the fleet's version wins for one file: the rest loads, or the whole set is a conflict.
- Replay of today: the landing of 17:41 (importer without its definition) and m04's flood.

## Order of work

1. Follower never splits (gaps 2 and 3), with the replays. This alone removes the half change for existing sets.
2. Check at publisher and follower (gap 5).
3. `begin` and `commit`, findings (gaps 1 and 6).
4. Large sets (gap 4).

## Open questions

- After which limit does a held set become a blocker? Proposal: 900 s, in `SetPolicy`.
- Workers on an older engine still split sets at the horizon; step 1 has full effect only when every worker runs it.
- Not measured yet: the cost of the check on the largest modules.
