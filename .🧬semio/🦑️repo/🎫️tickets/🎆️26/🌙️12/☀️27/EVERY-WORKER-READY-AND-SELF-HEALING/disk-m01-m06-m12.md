# 💽️ What fills g1-m01, g1-m06 and g1-m12, 27 December 2026, 05:36 to 05:42 CET

Read-only, from the machines' own disk count (`repo fleet mesh call <machine> status`). Nothing was deleted or collected. Sizes in GiB. Folders and categories overlap (a cache image lies inside a folder that is also listed), and copies that share space can be counted twice, so the rows do not add up. The count of m06 is incomplete (59 GiB not reached).

| | m01 | m06 | m12 |
|---|---|---|---|
| Free at about 05:40 (volume 228) | 7.1 | 7.6 | 9.4 |
| Free at about 05:00 | 14 | 7 | 11 |

## Regenerable by the rules of our own code

These categories have a removal tier in the disk rules (`🕸️mesh/🟨️.mjs`, line 1206), so the worker may rebuild them. "Regenerable" does not mean "free now": mounted images are in use, and part of it is kept on purpose.

| Category | m01 | m06 | m12 |
|---|---|---|---|
| Build images | 1.1 | 8.5 | 0.7 |
| Placed images (`~/.l/…/p-16c1dec9`, mounted on m06 and m12) | under 0.3 | 6.0 | 5.5 |
| Retained images of earlier builds | 0.7 | 7.7 | 1.3 |
| Old build views (overlays) | under 0.3 | 6.1 | 5.8 |
| Worktree cache | 1.7 | 0.7 | 1.3 |
| Run logs | 2.0 | under 0.3 | 0.4 |
| **Sum, upper limit** | **5.5** | **29.0** | **15.0** |

How much of it is free to go only the machine can say, since it knows what is in use. A request without deletion shows it (not run, because it writes a request to the fleet store):

```bash
repo fleet collect g1-m06 --dry-run
```

## Large, but not certainly regenerable: please look first

| Machine | Folder | Size | What we know |
|---|---|---|---|
| m01 | `~/.rb` | 37.5 | holds a second checkout, `~/.rb/pg`, with two mounted cache images, so it is in use. May hold unpublished work |
| m01 | volume `/Volumes/SemioBuild` | about 35 | inferred: the other volumes of m01 hold 61, those of m06 and m12 about 26 |
| m01 | `~/.l` | 31.6 | mostly our build area; current and old overlays not told apart |
| m01 | `/Applications` | 15.8 | programs |
| m06 | `~/t` | 30.6 | unknown. Counted as 10.2 at 04:48: it grew, or the first count was incomplete |
| m06 | temporary folder `/var/folders/…/T` | 5.2 | unknown |
| m12 | `~/Library/Caches` | 109.0 | the name says cache, but our own state lies in it too (`semio/state`, with mounted images). Nine folders could not be read. Do not empty it as a whole |
| m12 | `~/.l` | 27.5 | as on m01 |
| all | `~/.cache` | 20 to 27 | mixed; not broken down |
| m06, m12 | `Documents/semio/.git` | 17.7 and 19.6 | history. m12 has 2.5 under `.git/cursor` |

## Never delete

Files set aside by the replica (`.cache/f/lost`): m01 772 rounds, m06 3,028, m12 248. They are small (together about 0.2 GiB) and may be the only copy of somebody's work.

## Suggestion

1. m06: largest certain share. Dry run, then the user decides.
2. m12: leave alone while somebody repairs it (sync paused, `rebaseline` from g1-m03).
3. m01: little is certainly regenerable. The user decides about `~/.rb` and the SemioBuild volume. It lost about 7 GiB within 40 minutes, so something is writing there; not examined.
