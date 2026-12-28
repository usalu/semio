# Why g1-m08 leaves files unmerged although `git merge-file` over the 5a8 base is clean

Read-only research, 27 Dec 2026. `R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree`. Code is the current source; I did not check that it equals the running digest `e13d499a7060`.

## Conclusion

- **The merge base is not the base 5a8 names.** It is m08's register row: the version m08 last applied (or merged) at that path. A conflict can leave the row behind, and every later version is then merged over that old base and clashes again.
- **The "clean" merge would lose hub work in 2 of the 3 files.** Over the 5a8 base, `slice-pool` would drop all 19 lines the hub added since `6c7b42ed`, and `land` would drop 3 hub lines. Not merging these two is correct. Only `policy.json` is a safe merge that was refused.
- **Do not resolve `slice-pool` or `land` with `keep-local`.** That publishes m08's file over the head.

Certainty: the base rule is read from code; the 10th file is byte-for-byte proof of it. The exact stale row of each of the three files is **inferred**, not observed.

## 1. Conditions in the native code (`R/🔁️replica`)

`F` = `🛬️engine-follow/🦀️.rs`, `M` = `🔀️merge/🦀️.rs`.

| Where | Condition | Result |
|---|---|---|
| `🛬️engine-follow/🧳️sets/🦀️.rs:37-39, 102-109` | set member: local differs from the row, the event base and published content | leaves the set (conflict event, reason `set`), goes to `put` |
| `F:457` | file exists and differs from the row | otherwise the inbound put is installed |
| `F:461` | no row, and local is the event base or in the lineage | apply |
| `F:469`, `F:341-346` | local bytes are published or a stale receive-only tree, and not unpublished work | replaced (`lost-apply`) |
| `F:476-479` | row already names the inbound sha | local kept, no merge |
| `F:201-203` | **base = row sha; only without a row, `bases[path]` (the head event's base)** | |
| `F:206` | no base | unmerged |
| `F:208-210` | a side over `mergeBytes` | unmerged |
| `F:212-213` | base, local or inbound unreadable, or base hash mismatch | unmerged |
| `F:214`, `M:114-115, 131` | over 8 MiB, binary, over 4096 edits, overlapping **or touching** hunks, or merged == inbound | unmerged |
| `F:485-489` | unmerged and `.cache/f/conflicts/hold` exists | conflict event, **row unchanged** |
| `F:491-492` | unmerged, no hold file | inbound bytes to `lost/`, **row advances to the unapplied head** (`F:184-196`) |

"Receive-only" is no merge condition. It only affects `F:469`, `F:650` and `reapply_kept_rows` (`🔄️engine-refresh/🛬️follow/🦀️.rs:63, 193-208`).

## 2. Which base, and the journals

The event's `base` is not used for the merge while a row exists. All base blobs named below exist in the store. No g1-m08 event for these paths since 20 Dec. g1-m04 rows with `base None` that republish an unchanged sha are left out. Times are local, day of December. All 5a8 bases in `stage.json` equal the `base` of the g1-server events.

### policy.json (m08 written 23 13:47)

| origin | time | sha | base |
|---|---|---|---|
| g1-server | 20 01:26 | 44302e8f | 874071d1 |
| g1-server | 20 08:32 | 15aac28f | 44302e8f |
| g1-server | 20 16:46 | 972ce651 | 15aac28f |
| g1-m13 | 20 16:50 | 15aac28f | 972ce651 |
| g1-server | 20 16:56 | 972ce651 | 15aac28f |
| g1-server | 20 17:41 | 616f8aea | 972ce651 |
| g1-server | 20 21:12 | 9976faee | 616f8aea |
| g1-server | 25 09:03 | 1c51e3a9 | 9976faee |
| g1-server (5a8) | 27 10:51 | ed7bc352 | **1c51e3a9** |

### land/🔣️.json (m08 written 26 15:59)

| origin | time | sha | base |
|---|---|---|---|
| g1-m04 | 20 | d57e1349 | none |
| g1-server | 23 08:37 | 59e65444 | d57e1349 |
| g1-server | 23 10:00 | cc04510c | 59e65444 |
| g1-server | 23 11:24 | b02cf798 | cc04510c |
| g1-server | 24 00:14 | c1992e46 | b02cf798 |
| g1-server | 24 01:28 | 5e7ec14c | c1992e46 |
| g1-server | 24 20:59 | e531d9c5 | 5e7ec14c |
| g1-server (5a8) | 27 10:51 | 0f7d91dd | **e531d9c5** |

### slice-pool/🟨️.mjs (m08 written 26 21:13)

| origin | time | sha | base |
|---|---|---|---|
| g1-m14 | 20 05:56 to 06:19 | 87a6fa01, a8ec3ed8, 5146ecc3, 4dfa94e1 | chain from d27b51d4 |
| g1-m03 | 20 11:31 | 6c7b42ed | 4dfa94e1 |
| g1-m21 | 26 18:25 | 233e17ce | 6c7b42ed |
| g1-m15 | 26 18:28 | d0a7779c | 6c7b42ed |
| g1-m21 | 26 18:35 | 24459500 | d0a7779c |
| g1-m15 | 26 19:35 | 61bf715f | 24459500 |
| g1-m15 | 26 23:17 | f611c201 | 61bf715f |
| g1-server (5a8) | 27 10:51 | ffa1adcb | **f611c201** |

### Merged examples

| file | origin | time | sha | base |
|---|---|---|---|---|
| resilience/🟦️.ts | g1-server | 20 17:24 to 20:06 | 77038522, a277fb90, 03b75523, 21b8f835, 42231dc7, ccf76b42 | chain from d67431e0 |
| | g1-m17 | 24 18:51 | 6d693d53 | ccf76b42 |
| | g1-server (5a8) | 27 10:53 | 68499ca5 | 6d693d53 |
| unit-cache/📜️core.ts | g1-m03, m14, m16, m12, m01, m18, m20 | 20 to 23 | ac95f966 … eb9d137d | chain |
| | g1-m02 | 23 15:27 | 0bcc4918 | eb9d137d |
| | g1-server (5a8) | 27 10:51 | 229ac889 | 0bcc4918 |

### What m08's edit was derived from, against the 5a8 base

| file | 5a8 base | m08 content compared with hub history | m08 row must be (inferred) |
|---|---|---|---|
| slice-pool | f611c201 | lacks 19/19 added lines of 6c7b42ed→f611c201, still has 6/7 removed ones | about 6c7b42ed |
| land | e531d9c5 | lacks 3/6 added lines of d57e1349→e531d9c5, still has 2/4 removed ones | d57e1349 or cc04510c |
| policy.json | 1c51e3a9 | has all of 9976faee→1c51e3a9, plus own lines | 9976faee or older |

## 3. One condition, tested on every file

**Condition:** the merge of (register row, local, head) is clean under the native merge; the row is not moved by a held conflict.

Test: the TypeScript twin `mergeTextV1` over journal blobs, local = the `after-5a8` copy.

| file | state | over 5a8 base | over an older row | fits? |
|---|---|---|---|---|
| slice-pool | skipped | clean | conflicts for 6c7b42ed and every later head | yes, row inferred |
| land | skipped | clean | d57e1349 and cc04510c conflict with all later heads | yes, row inferred |
| policy.json | skipped | clean | 9976faee conflicts with 1c51e3a9 and ed7bc352 | yes, row inferred |
| resilience schema | merged at 2nd try | conflict (10:53 version 8d115d8b over 6fd335db) | **`merge(6fd335db, m08 pre-copy, 22e3a8e8)` equals m08's result byte for byte** | **yes, proven** |
| host-capacity decision, store roots test, script-inputs .mjs, retention .d.mts, retention .mjs, retention test | unmerged | conflict | conflict for every journal base tried | yes |
| unit-cache core.ts, script.ts, uploader, leaks test, schema, offload, offload test, release-yield schema, graph load, resilience .ts | merged | result already contained | pre-merge copy not available | **not testable**, no contradiction |

No file contradicts it.

Notes:
- In the 10th file the row stayed at `6fd335db` after the 10:53 conflict. Had it advanced to `8d115d8b`, the 11:02 merge would have conflicted. So m08 behaves as with the hold file (`F:485-489`).
- `graph/📥️load`: g1-m07 put `fbc2def5` at 27 09:45 on `0e560446`, and the 10:51 server event names `7499385c`. m08's row there cannot be read from outside.
- Time, path, set membership and receive-only do not separate the groups: skipped and merged files share set `1798365085935` (147 members).

**Missing fact to close it:** the `base` field of the `conflict-detected` rows with reason `diverged` for the three paths in m08's `.cache/f/conflicts/events.jsonl`, and whether `.cache/f/conflicts/hold` exists there.

## 4. TypeScript twin

It decides the same. `🛬️materialise/🟦️.ts` `mergeLocal` (about line 283) takes `known.sha256` as base and refuses a result equal to the inbound content. `openConflictV1` (333-339) keeps the row when held. `mergeTextV1` is documented as the byte-exact twin. I did not check whether TS also has the fallback to `bases[path]` without a row.

## 5. Proposed fix (no code)

Do **not** simply switch to the event base: it silently reverts hub work (`slice-pool`, `land`).

1. After a conflict over the row, try the head event's base `B` only if the local file already contains every hunk of row→`B` (added lines present, removed lines gone). Then merge `(B, local, head)`. Otherwise keep the conflict.
   - By line comparison: `policy.json` passes; `slice-pool` and `land` stay conflicts. The hunk-level rule itself is not tested.
2. Record in the conflict the row base, `B` and the lines a merge over `B` would drop.
3. Files: `R/🔁️replica/🔀️merge` (containment check, shared vectors first), `🛬️engine-follow/🦀️.rs` `merge_local`, TS twin `🛬️materialise/🟦️.ts` `mergeLocal`.
4. **Needs a new native binary**; TypeScript alone does not change m08.

Separate defect seen on the way: without the hold file, `keep_local` moves the row to a head that was never applied (`F:199-200` already names blocker `g1-server-1301`). The next merge can then be clean and drop hub work, for example `merge(f611c201, local, ffa1adcb)` for `slice-pool`. It should not move the row.

Without a new binary: on m08, take the hub version of `slice-pool` and `land` and re-apply m08's own changes by hand; `policy.json` can be merged over `1c51e3a9`.
