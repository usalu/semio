# 🧺️ Graph closures: six reds, their causes, and the repair

Read on 2026-12-27; no test run. `C` = `…/🕸️graph/📏️headroom/🧾️closures/🟦️.ts`, `K` = `…/🧾️closures/🧪️tests/♻️groups/🧰️common/🟦️.ts`. Log: `🗑️generated/graph-open.log`. The closures file on live equals the stage's base.

## A foreign member's file: kept, on live and with the part
Live: `C:195` captures first, `C:91` calls `retirementCatalog`, which (`C:129`) throws `Retired graph member changed` before anything is renamed or unlinked. With the part the throw is caught and the record and its folder become trusted rows; no unlink path takes them. **One exception on both:** a file in the retired folder *named* like a travelled spill (only `owner-peaks.json` or its `.N.tmp` can match) was deleted with the group whatever it held.

## Causes
| Red case | Course | Caused by | Wrong side |
|---|---|---|---|
| `member-changed`, `new-member` | capture → record set aside (printed, log 2831 and 3469) → `invoke()` succeeds, state unchanged → `K:66` calls `fixture.withWriter` **inside** the outer `withMaintenance` → the fixture refuses (`📥️inputs/💾️storage/🟨️.mjs:421`, maintenance flag) | the new test | test (order). No hold leaks in the program: `accept` clears its flags on both paths |
| `ancestor-changed` | mutation renames `<id>.d` to `<id>.d.old` and creates a new one → new folder: `Bound retired graph namespace changed`, set aside → `.d.old` belongs to no record → `C:131` `Unknown graph retirement catalog member` | the part is incomplete (live refuses one step earlier) | program |
| `ancestors above the image root`, `travelled spill settles` | one `invoke()`; the retirement window is 15 s (`retirementWindowMilliseconds`), captures take longer on a loaded machine → `partial`, the members are gone, the record file is left for the next call | not the part: the two differ from live only if something is set aside, and nothing was | test (asserts full settlement from one call). Expect the same red on live under load; your live run decides |
| `travelled spill foreign-member` | the unknown file makes the member check fail → set aside → the call resolves | the part, on purpose | test (asserts the old refusal) |

## Two designs
**A. Keep the part and complete it.** It already renames nothing and deletes nothing of a changed group: the decision is taken again in every capture, so there is no state the next clean-up could miss. About 20 lines exist.
**B. A new "skip the whole group" mechanism.** Skip a record whose folder does not verify, name it once, clean everything else, no renaming. That is what A does; a new one would be A rewritten, with the 9 proven cases to prove again.

**Chosen: A**, with three corrections that A needs either way:
1. **Unknown catalog entries** (no record binds them) are kept and named once (EN, DE) instead of refusing forever. While one is there, every closure leaf is retained, because what it references is unknown. This replaces the three `Unknown/Unbound graph retirement …` refusals; the data they protected is protected by never touching the entry.
2. **A travelled spill is name and form:** `owner-peaks.json` within 1 MiB matching `TravelledPeaks` (object of arrays of numbers ≥ 0). Anything else is an unknown member and stays with its group. No other spill pattern can match inside a retired folder.
3. **A kept group no longer protects a new generation at its place.** The part protected the source path forever, so one changed group would have stopped that namespace from ever being cleaned again. It is now protected only while the planned folder itself is still there.

Unchanged and still refusing: an unreadable or forged record file (`Closed graph retirement intent required`, `Authenticated graph retirement plan required`), and a changed group of a plan that is not yet committed (`Prepared graph retirement member changed`), because nothing was retired yet.

## Cost of a kept group, and who removes it
The retired folder plus its record: one optional graph group, a cache, within the optional quota of 1 GiB for all groups together. It lies in the graph partition image, so it takes space there, not beyond. It is not counted against the live quota (only `inference/` is), so it causes no extra eviction. **Nobody removes it automatically.** A person deletes `retired/<id>.json` and `<id>.d`, or resets the graph cache; the line now says so. An unknown entry additionally keeps closure leaves until it is removed.

## Built: `graph-closures-2-stage` (`graph-closures-2-stage.py`)
A copy of `graph-closures-stage` with the three corrections and these tests; type check: 0 new errors (1 old one in `📡️session/📏️bootstrap`). **No test run.**
- `K`: the follow-up publication and capture run outside maintenance; the four kept cases run through the clean-up until it is not partial.
- New case `cleanup-again`: clean-up, a second one directly after it, a new publication, and a third clean-up that retires the new group while the kept one stays byte for byte.
- Ancestry file: full settlement is awaited across windows; `foreign-member` now expects the clean-up to resolve and the catalog to be unchanged after two runs; new `foreign-spill` (`owner-peaks.json` with foreign content is kept).
- `🧺️set-aside`: the form of owner peaks and the text for an unknown entry.

**Watch in your run:** the foreign file has one more scenario and the ancestry file one more, each about two to three minutes on a loaded machine; a file budget may no longer fit.
