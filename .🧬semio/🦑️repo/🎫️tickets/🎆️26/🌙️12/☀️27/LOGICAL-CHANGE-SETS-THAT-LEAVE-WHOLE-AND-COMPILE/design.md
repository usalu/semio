# 🧳️ Logical change sets: design (27 December)

Builds on what exists; no second mechanism:
- **Transport**: `🔁️replica/🧳️change-sets` (set marks, all-or-nothing receiver; since 04:29 today also the open-set record of g1-m10, source only).
- **Author side**: `🧩️change-group` (23 December): hold rows in the conflict log. The running daemons do not publish a held path, so this works with today's binary.
- **Detector**: `🧩️missing-half`.
- **Merge**: `🔀️merge` (three-way by lines, limits, twins in Rust and TypeScript).

## Measured today

| Fact | Number |
|---|---|
| Guard on the hub, observing since 24 December | 2,197 would-holds: 103 completed, 1,805 still incomplete after 15 minutes |
| Why | 11,344 of 11,911 missing names are files absent now; the frequent ones are generated `📤️dist` files, and backup trees below `.🧬semio/🌐hub` are among them. Not every row was looked at |
| Files the guard skipped for its processor limit | 3.6 million (it also looks at received files) |
| Burst of g1-m10, 04:11 to 04:41 | 1,188 puts, none marked as a set (limit 256) |
| Of these, written on a version that was not current | 17; in 14 files 180 lines of others are missing on live |

So the guard must not be switched to hold as it is: it would delay nearly everything and then send it incomplete.

## States (one fold over `.cache/f/groups/events.jsonl`)

| State | Meaning | Leaves by |
|---|---|---|
| `open` | being edited, or by hand (`repo land change begin`) | quiet for 3 s, or `publish` |
| `checking` | closed; compile and types run on a worker | verdict |
| `held` | with one reason: `missing`, `compile`, `types`, `base-moved`, `check-unavailable` | repair, merge, or release by hand |
| `released` | how: `passed`, `unchecked`, `by-hand` | end |
| `reverted` | the author took it back; both versions are kept | end |

Every event names author, members with base and content, and the reason. Both versions of each member are stored before the first hold, so a crash or a displaced file never loses a set.

## 1. Closed sets
- **Only own edits are looked at.** A changed file whose content is the newest journal version of its path was received and is skipped. This needs an incremental index of the journals (reading six days took 5 s here; afterwards only the tails).
- A set is the connected group of own unsent edits: import, `mod`, `#[path]`, `include_str!`, manifest entry. Created files count. Unrelated edits form separate sets.
- Generated output, ignored files and backup trees are never "missing".
- A set that lacks a file is `held: missing`. It is **not** sent after 15 minutes any more; the author gets one notice at once and one after 15 minutes.
- More than 256 files: split along the dependency order, created files first, each part closed in itself. If a cycle is larger, it stays held and says so (needs the new binary).

## 2. Compile gate
- Touched packages come from the graph. TypeScript: type check of the members and their importers. Rust: `check` of the package and its direct dependents.
- It runs on workers from the author's content (inputs travel by hash), so nothing has to be published first. The hub never compiles for it.
- **Red holds only if the set is to blame:** an error in a member, or in a file that refers to a member and was green before. A package that was already broken does not block anybody.
- **Slow or not runnable:** after 10 minutes without a verdict a *closed* set leaves as `unchecked`, visibly. Reason: if the fleet is stuck, the repair itself must get through. A red verdict never expires.
- Edits during the check restart it for the new content only; the old verdict is dropped.
- **Sharing a half-finished state:** `repo land change release --reason "…"` sends it marked `by-hand`.

## 3. No lost updates
- Before a set leaves, each member's base is compared with the newest journal version.
  - Same: go.
  - Different: three-way merge. Clean: the merged text replaces the member and the check runs again.
  - Conflict: `held: base-moved`, both versions named, notice to both authors. Nothing is overwritten.
- After the fact, for writers without the guard: an audit over the journals finds every put whose base was not current and whose content lacks lines the other version added. It reports to the author and to the blocker list once per path. **This runs from the hub alone and would have found today's 14 files.**
- Events only, no CRDT: the journal already carries `base`.

## 4. Fewer tool restarts
- **Decided on 28 December, 21:30 (measured with `tool-quiet-time.py`):** a set that touches a file the tools are built from leaves by the clock, the same on every machine: every 30 minutes until `set-base` holds and merges, then on the full hour. It needs 2 minutes of quiet; the tool check, later also the base check, runs right before. The main session's landings follow the same clock later. The rule before (60 s of quiet, at most 5 minutes) would leave 219 bundles a day, the half hour 38, the hour 21, because machines that wait each for itself do not wait together.
  - **Leaves at once:** by hand with a reason, and always a repair of tools that cannot be promoted.
  - **Visible to the author:** what waits, until when, and how to send it now: one notice when a set begins to wait, and a row in `repo land change status`.
- Fewer promotions per set is the receiver's part: `worker-readiness`.

## What works when

| Part | Today's binary | New binary (held by the user) |
|---|---|---|
| Closed sets, gate, base check on the author's machine | yes, TypeScript | |
| Audit of lost lines | yes, TypeScript | |
| Leaves as one set | nearly: 26 of 30 measured on 23 December | always (holds read once per pass) |
| Receiver: whole or not at all | no: gives up after 5 minutes, ignores sets older than 15 | open-set record of g1-m10, plus "never in parts" |
| Sets above 256 files; held deletions | no | yes |
| Held file is safe from an incoming version | no: the incoming one wins; the saved copy is merged afterwards | incoming version waits or is merged |

The Rust part is `change-groups-engine-stage` (never compiled), to be rebased onto g1-m10's change. g1-m10's record stays; its missing piece is that incomplete sets still end after 5 and 15 minutes.

## Failure cases

| Case | Result |
|---|---|
| Guard dies | holds stay; recovery finishes checked sets and keeps the others held with their copies |
| Machine crashes while writing | the log is written first; the set is finished or put back |
| Two authors, same file, both held | the first released wins the base; the second merges or parks |
| Author never returns | the set stays held, is listed for everybody, copies stay |
| Journal index behind | the set waits; it never assumes "current" |
| Worker lost during the check | check runs again elsewhere; after 10 minutes `unchecked` |

## Order, each stage useful alone
1. `set-audit`: lost lines from the journals (reports only).
2. `set-guard-scope`: own edits only, no generated files. Still observing.
3. `set-closure`: connected sets, no sending of incomplete sets.
4. `set-base`: base check, merge, parking.
5. `set-gate`: compile gate.
6. `set-engine`: Rust, for the next binary.

Switching to hold: first g1-m21 and g1-m18, only after a day of observing in which every sampled hold was right.

## Added on 27 December, from live cases

- **Authorship is the journal put, not possession.** `received-pool.ts` existed in two versions; g1-m08 held the matching importer only because it had received it. A set is taken whole from the machine that published its members.
- **A pass must keep taking in.** g1-m10 overwrote 11 files because one publish pass of 17 minutes took nothing in. The base check has to run per file directly before its put, against the journal, not against the register loaded at the start of the pass (new binary).
- **`unchecked` frees only the compile gate**, never the closure, and is counted per day.
- **Conflicts are the normal case:** of 1,466 overwrites since 19 December a clean merge would have saved 226. Parking with a notice is the main path.
- **New files are slow even on the current hub binary:** 150 files put live at 05:12 took more than 14 minutes to leave, by the walk in path order. Created files first needs the new binary; a hint names them earlier.

## The price of an incomplete set (measured on 27 December)

An importer that arrives without its new file does not only stop builds; people write the file again.
- 17 unpublished local versions on four machines (g1-m06 12, g1-m17 2, g1-m01 2, g1-m02 1) existed for files another machine had already written; 15 of them export the same names (rebuilds, inferred).
- 14 more files exist in two to four different versions on g1-m03, m07, m11, m15, m20 and m22 (`rival-versions-2026-12-27.tsv`).
- One of the rebuilds became a design of its own (`DocumentLibrary/session`, per document instead of per page) and now needs a decision, not a merge.
- Bringing the original later replaced those local versions, because today's daemon lets an incoming version win over an unpublished one.

Rules that follow: a set never leaves without its new files; an incoming version never replaces unpublished local content; a restored file goes live only after all reachable machines were compared by checksum, and stays out where another version exists.

## Tool check: before the compile gate, first to be built (27 December, 06:20)

On 27 December two published files stopped the promotion of the repo tools one after the other (hub, from `blocked.json`): from 05:47 a missing export (`readReceivedCutScopedPluginRosterV1`), from 06:07 a TSX file pulled in by a literal `new URL("….tsx", import.meta.url)`. At 06:12 one of 16 machines served.

- **Who:** every set with a member that the tool builder reaches: in the file list of the last good tools (all entries), or newly named by such a file.
- **What:** the builder's own functions, no copies: references (`closureLiteralSitesV1` and `closureEntrySitesV1` of `caching/bootstrap/tools/authorizers`; **not** `commandUrlReferences`, which the capture does not use: a fix tested against it went live at 06:16 and blocked the tools again), every target exists and has a kind the builder can load, parse, named exports, no undeclared computed entry site. On the tree as the others will have it: live plus the set.
- **When:** after the closure, before compiling. Runs on the author's machine; target under 5 s; no worker needed, so it also works when the fleet stands still.
- **Red holds the set, always.** It is never `unchecked` by time; the author's release by hand with a reason is the only way past it.
- All findings of a set are reported at once with importer and target, not only the first: today the second fault was hidden behind the first.
