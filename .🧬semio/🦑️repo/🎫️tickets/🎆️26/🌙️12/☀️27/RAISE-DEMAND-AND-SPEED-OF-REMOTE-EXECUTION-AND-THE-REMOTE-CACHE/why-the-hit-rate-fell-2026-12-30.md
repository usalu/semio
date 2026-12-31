# 📉️ Why the hit rate fell to 34 % on the evening of 30 December 2026

Sources: the hub's records only (`repo fleet status --section=rates` at about 22:36, the cache's log, its index and drop log, the heads of the graph rounds in `.cache/f/owner-pool-waves`). No machine was asked. Scripts: `cache-kinds.py`, `cache-clos.py`, `cache-drops.py`.

## 1. New keys or dropped ones (last hour)

- 43,072 misses: 42,927 never seen (99.7 %), 130 dropped by retention, 15 stale. 15,312 hits.
- 14,785 misses (34 %) are the hub's own. Without the hub the rate is 33 %, so it is not the cause.
- The rate counts mostly graph records, not compiles: g1-m17 had 6,225 misses and no compile. Units in the same hour: 1,782 compiled, 20 taken from the fleet, 265 from the machine's own store, 2,808 stored.

## 2. Refusals

- 323 in the hour at 22:36: 317 timeouts on 17 machines (g1-m08 and g1-m17 44 each, g1-m14 39, …), 6 without authorization, on the hub.
- The count was 129 at 22:29 (main session). The cache's log shows its two worst minutes at 22:21 (28.1 s, 170 requests at once) and 22:24 (20.0 s). Inferred: most came then, since the figures are published every five minutes. Not at the renewal of 21:39 (worst request 5.7 s).
- 22:21:02 is also the landing of the gap in `value`. Same time, no proof of a link.

## 3. Does a landing change keys for everybody? Not shown; the first answer (22:40) was wrong

Corrected at 22:52. The first version blamed `commandRevision`, a fingerprint over the files of the Cargo command. That is wrong: `74234e98` is the digest of the word "null" (a read that computed no command inputs), `a4c135c3` a constant of the recipe. Two kinds of read, no change on live. Proof in `design-command-revision-out-of-the-key-2026-12-30.md`.

What the hub's own log says (`.cache/f/graph-server/read.log`, the read that started at 20:17):

- "no machine holds a complete generation of the whole workspace and none is reading it: this machine reads it once and offers it to the fleet". 2,496 of 6,063 project records were present, 3,567 to infer or fetch.
- 21:04:45 the hub published all 6,063 projects as work for the fleet. That fits the rise of new graph records from 20:40 on (8 to 62 per 20 minutes before, 3,569 to 5,301 after). Inferred: this read is the cause.
- For the 296 projects whose reason it names, the most frequent first row that no longer holds is the stamp `inferrer:project-nodes` (212 of the lines): recorded `e9dd893e` (version 1), now `62e29664` (the schema says version 2). The logs of the hub of 29 December, 22:51, and 30 December, 00:02, name the same two values. So it changed before that, NOT tonight.
- Retention explains only a small part of the rise: 13 entries dropped between 16:00 and 20:00, 1,911 between 20:00 and 21:00 (median age 1.4 h).

So: a deliberate change of such a stamp makes the records of all projects stale at once. An ordinary landing does not, by reading of the code (a record refers to the command's files, it does not contain them). No landing of tonight is shown to have cost the fleet its hits.

**The read is very slow.** 494 of 6,063 projects done at about 22:50, one hour and 45 minutes after publishing (457 from the fleet, 37 on the hub). At that pace about 20 more hours.

Rust units: no sign of changed keys. The part of their key for toolchain and wrapper was the same at 16 h and 18 h on the hub; later hours have too few compiles to say.

## Open

- Why the read progresses so slowly, and why it began at 20:17.
- g1-m16 compiled 620 units in the hour and stored none.
- `cargo-command` holds 4,140 files; an edit of any of them should re-run every Rust task (agent, by reading). To be narrowed, see the design note.
