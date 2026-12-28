# 🏡️ Making `.cache/b/r` a recognised partition (plan, 27 December 19:30)

Nothing in `.cache/b/r` was changed.

**History (19:35): the first version of these steps wrote the anchor alone and was dangerous.** lean-builds found it, checked here in the code: `meshRemoveUnrecoverableImagesV1` (`🕸️mesh/🟨️.mjs:1522`) deletes a folder `.cache/b/<name>` whole when it holds `fixed.dmg` or `fixed.dir` but no valid `image.json`, once the file is older than the quiet time. It asks for no open file, no lease and no content. So an anchor without a receipt would cost the 19 GB after a quarter of an hour. Anchor and valid receipt must come together, within milliseconds, or not at all; the way back must not pass through that state either. The steps below are the new ones.

## Why a start wants to move it

The partition is healthy, but nothing says so. A partition is recognised by one of three files beside `m`: the image `fixed.dmg`, the anchor `fixed.dir`, and the receipt `image.json`. `.cache/b/r` has none of them; it is a bare folder `m`, made anew by the Rust fallback on 25 December at 22:16:51. The product takes "an `m` and nothing else" for the leftover of an interrupted birth and moves the content aside. The format of the content is not the reason, and no rule needs to be weaker.

## What the trial shows (`adopt-trial.ts`, code of the promoted command `runtime`, all quiet, nobody working)

| Beside `m` | Start of Nx | Content |
|---|---|---|
| nothing (today) | goes on | **moved aside** |
| empty `v` and anchor | path answered | stays, same folder |
| `v`, anchor and receipt | path answered | stays, same folder; verdict `open`, state `attached` |

With the anchor alone the general opener still refuses ("a partition without a receipt … stays"): a run ends with a message, the content stays. With the receipt the partition is a normal one.

This is the form a directory partition has when it is in use: the content in `m`, the empty placeholder in `v`, the anchor naming `v`. `.cache/b/l`, `d` and `o` look like that. So the content need not be taken out and put back.

## Trial with the sweep of the mesh program (19:30, `adopt-trial.ts`)

| Beside `m` | Start of Nx, all quiet | Sweep, 16 minutes later |
|---|---|---|
| nothing (today) | moves the content | leaves it alone |
| anchor only | stays | **deletes everything** |
| receipt only | moves the content | leaves it alone |
| anchor and receipt | stays | stays |
| empty anchor and receipt | stays | stays |

Only one state is good at both: anchor and receipt.

## Steps (new, after the answer of lean-builds)

| # | Step | Condition |
|---|---|---|
| 0 | `sweep-keeps-content-stage` live and the installed mesh program renewed on the hub | main session |
| 1 | One script, once, under the lease `native-fixed-image:<absolute .cache/b/r>`: make `v`; write `fixed.dir.new`, read inode and size; write `image.json.new`; rename both back to back, anchor first; on any failure after the anchor remove `fixed.dir` at once | one line to the main session before |
| 2 | Compare; one small `repo cargo check` | |
| 3 | The observed start of Nx | |

Way back: see the last section; the first version of this line was wrong.

By reading (lean-builds): with a receipt `repo cargo` should stay on the plain store, reason `store-Unavailable:identity`; `cargo-stores-stage` has to be adapted before it lands; the receipt needs `size` as a positive whole number and no `format`; size 48 GiB; the emergency clean-up can take `r` as a whole today already, below 24 GiB free, anchor or not.

## Not covered

- The emergency clean-up lists `b/r` as a whole partition it may take. An anchor does not protect it from that; `retained-births-stage` and the change to its list do.
- Not tried: the general opener and Nx themselves; only the functions that decide about moving.

## Hold and order (main session and lean-builds, 19:40)

- No anchor and no receipt is written anywhere, `.cache/b/p` included, before the repaired sweep runs in the installed mesh program of the hub. It comes in one common mesh version 41, after the user's yes: the healer installs mesh changes by itself as soon as they are live.
- Order of writing, once that is so: anchor, receipt right after it. Order of the way back: receipt first, then anchor, only with the repaired sweep installed.
- Trial to repeat before that: every state of the table with a real collect of the repaired program, and one break between the two writes in each order, with an opener and a collect after it.
- Then all nine commands promoted, then the word of the main session.

## Trial with breaks (19:50, `adopt-trial.ts`, repaired sweep of `sweep-keeps-content-stage` against today's)

All quiet, sweep as if 16 minutes had passed. "Start" is the question that decides about moving, from the promoted commands, not Nx itself; of the mesh program only the two removing functions were called, no collect.

| State | Start | Sweep today | Sweep repaired |
|---|---|---|---|
| nothing, or only `v` | moves | stays | stays, reported |
| anchor written, receipt not yet | stays | **deletes** | stays, reported; completed afterwards: `open` |
| anchor and receipt | stays | stays | stays |
| receipt without anchor (other order, or way back with the anchor first) | **moves** | stays | stays |
| receipt removed first, anchor still there | stays | **deletes** | stays, reported |
| empty anchor without receipt (`.cache/b/p` today, were it not exempt) | stays | **deletes** | stays, reported |
| torn receipt | stays | **deletes** | stays, reported |
| anchor, nothing in `m` (control) | – | removes | removes |

**Conclusions**
- Writing: anchor, then receipt. With the repaired sweep every break is harmless.
- Way back, once the repaired sweep is installed: the other way round than planned: receipt first, then the anchor. Then a break is harmless as well, also without the ban on Nx until the last step. With today's sweep it would be the deletion.
- A last step remains: with the anchor gone, the partition is "nothing" again, and a quiet start moves it.

## The real opener (20:05, `adopt-opener-trial.ts`)

Scratch checkouts with 3,063 entries in `m`, opened with the function TypeScript builds use, writes outside the scratch folder denied by the system. Code of the live tree, guards included.

| State | Answer | Content |
|---|---|---|
| anchor and receipt | opens, twice, a file can be written | stays, same folder |
| anchor only | refuses ("is not born", or "without a receipt … stays") | stays |
| **receipt only, quiet** | takes it for a torn image, **moves the whole partition to `torn-<id>`** and tries to create a disk image in `r` | complete, but in `torn-<id>/m`; `r` is new and empty |
| receipt only, written just now | refuses, "try again in 10 minutes" | stays |
| empty anchor and receipt | refuses | stays |
| torn receipt | raw JSON error | stays |

**So "receipt without anchor" must never exist, not for a moment.** Writing: anchor, then receipt. Way back, only with the repaired sweep installed: receipt, then anchor. Both pass through "anchor only", which refuses and keeps everything. The older sentence above, way back with the anchor first, is void.

Not shown: Nx itself, several openers at once, a `repo cargo` writing at the same time, the real size of the partition (128 MB here), Linux, Windows.
