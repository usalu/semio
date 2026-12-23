# Change groups, step 1: facts and tonight's protection (23 December, about 21:00)

Details: `change-groups-facts-{sets,pipeline,land}-2026-12-23.md`, vectors `change-groups-vectors-2026-12-23.{json,md}` (11 cases).

## Facts

- **Change sets are already live.** Every Rust daemon marks the files of one publish round (`set: {id,size}`); receivers wait for all members and apply them together. Journals of all publishing workers carry marks today.
- **A set is a time window, not a change.** That is why today's cases passed: the other half came in a later round, or never left its machine.
- **The receiver gives up:** 60 s wait, 300 s abandon (then file by file), older than 900 s released, a locally edited member leaves the set, no crash recovery, not atomic across files for readers. No group undo. More than 256 files go unmarked.
- **`repo land` marks nothing**, it writes live files and the daemon cuts them into rounds. There is no verb to publish a group.
- **g1-m03's change set** (`🧩️change-set`) keeps a round back while one of its paths is undecided. With `history-paths` it covers the held-new-files cases (lowpoly, m11). It does not cover a change spread over several rounds (draw, svg, testkit, replication), a complete but broken group, or stale bytes. It stays the basis for round completeness; what is missing is an explicit group boundary.
- A check before publishing would have stopped 8 of 11 cases and partly 2 more; atomic applying is the only cure for the torn apply on m11; no protection listed stops stale bytes that carry the current base.

## Protection that works tonight (TypeScript, no new binary)

The running daemons do not publish a path that has a held row in `.cache/f/conflicts/events.jsonl`. So:

1. write the held rows for all paths of the change,
2. write the files (from a stage),
3. check the closure (references, exports, manifests),
4. append the resolved rows in one write, delete what the change deletes, drop one hint file.

**Proven on scratch daemons with both binaries in use (`fb1d489b`, workers; `b39454b6`, hub):** nothing left the sender while held; after release the three files (two puts, one delete) left as one set of 3 and the receiver applied it through the set gate. No live file and no fleet store was touched.

Limits, measured or read:
- Deletes are **not** held: they are made at release.
- A hold does **not** shield the file against incoming puts (the received bytes win, mine go to `lost/`): hold for seconds only, author in a stage.
- At most 256 files and 64 MiB per group.
- Helps the groups that use it (`repo land`, a `repo change publish`); edits made directly in live stay as before.

First use: `repo land` applies through it, so every landing leaves as one set. That change goes into the landing queue as a stage.
