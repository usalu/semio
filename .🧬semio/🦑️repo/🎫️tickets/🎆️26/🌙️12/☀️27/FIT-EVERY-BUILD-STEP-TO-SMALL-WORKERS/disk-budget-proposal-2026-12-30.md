# 💽️ Disk budgets that add up on a 256 GB Mac (proposal, 30 December 2026)

**The problem.** A 256 GB Mac has 228 GiB. Below 24 GiB free an emergency step deletes the whole Rust build cache, and the next build fills the disk again (24 hours to 30 December, evening: 73 times, 143 GiB). Our settings let our tools hold at least 262 GiB, and nothing adds it up.

**The proposal.** Each machine gets one total for our tools, in one place: what is left after everything else, **at most 94 GiB**. Cleaning starts at 28 GiB free. 94 is an upper end, not a promise.

**Subtracted first:** 24 GiB that stay free · what macOS, apps and swap use (45 to 83 by the counts below) · the person's files (11 to 109) · 30 GiB for our checkout (`.git` 10 once the 17.3 GiB of old packs are gone, measured; 9 for a second copy of the largest pack, measured; files and sync 11, sync 2.7 measured, rest assumed).

## What that gives, machine by machine (GiB)

From each machine's own count (date in December, time). "Other" is macOS, apps and swap; "person" is everything large that we cannot name as ours; "?" is what the count could not attribute. **Left** = 174 minus the three, at most 94. `*` under 32, see below.

| Machine, counted | other | person | ? | Left | Machine, counted | other | person | ? | Left |
|---|---|---|---|---|---|---|---|---|---|
| m01, 24th 02:22 | 83 | 48 | 21 | **22*** | m12, 23rd 00:20 | 46 | 57 | 0 | 71 |
| m02, 27th 12:56 | 46 | 72 | 9 | 47 | m13, 23rd 00:14 | 63 | 40 | 40 | 32 |
| m03, 23rd 02:03 | 62 | 77 | 12 | **23*** | m14, 22nd 22:19 | 66 | 14 | 47 | 47 |
| m06, 27th 20:51 | 53 | 91 | 0 | **31*** | m15, 26th 01:39 | 46 | 70 | 0 | 58 |
| m07, 29th 01:08 | 45 | 109 | 0 | **20*** | m16, 29th 05:45 | 46 | 102 | 0 | **26*** |
| m08, 30th 06:56 | 48 | 46 | 69 | **11*** | m17, 29th 13:21 | 46 | 35 | 31 | 62 |
| m10, 29th 23:10 | 55 | 92 | 0 | **27*** | m18, 29th 18:58 | 61 | 11 | 10 | 91 |
| m11, 28th 23:30 | 46 | 38 | 0 | 91 | m20, 27th 06:19 | 46 | 72 | 21 | 35 |
| | | | | | m22, 27th 06:56 | 46 | 51 | 0 | 78 |

**No count:** m04, m05, m09, m19, m21. **Read with care:** counts are up to eight days old; shared file copies are counted more than once; all of `~/.l` is taken as ours, which flatters m11, m12 and m18.

## The least a machine needs: 32 GiB

Dependencies 17 (the installer refuses less; from measured sizes) · one running build 6 (measured 1 to 4; the rest is margin, assumed) · tools 3 and built products 2 (measured images) · logs and graph 2, package sources 1, downloaded results 1 (measured or set in our settings). With only this, almost every job compiles from nothing.

**Finding, not a decision:** by these counts m01, m03, m06, m07, m08, m10 and m16 are under it, and m13 is at it. A machine under it would get no jobs of ours. At least m16 was given jobs on the 30th.

## What 94 GiB is divided into

| Area | GiB | Cost of being smaller | Possible today? |
|---|---|---|---|
| Compiler image (now 4 to 15.5) | 10 | one cold build; minutes **not known** | only **native release** |
| Rust build cache | 20 | when lost whole: about 10 % more units compiled in the next two hours (not proof of cause; one unit 9 s on average). At 20 GiB: **not known** | TypeScript, to build |
| Dependencies | 18 | refilling takes about 10 minutes | TypeScript, partly there |
| Built products | 12 | **not known** | TypeScript, not while in use |
| Downloaded results | 10 | fewer reused results; how many **not known** | TypeScript, first step written, not fully tested |
| Tools, graph, logs, other | 14 | **not known** | TypeScript, partly there |
| Running builds | 6 | a build waits | TypeScript; `repo cargo` needs the **native release** |
| Margin | 4 | | |

## One place that enforces it

The service on every worker that already cleans when the disk is short. It compares **one number**, what our areas really occupy plus what running builds have booked, with the machine's total. Over it, or under 28 GiB free, it cleans the area furthest over its share, oldest entries first, never a whole cache. It needs: disk size and free room, the real size of each area, its share, what is in use, the bookings, the largest git pack. It first only watches and reports for two days.

**Not solved by this:** the old git packs, the person's files, swap. **To decide:** the shares, and whether a machine under 32 GiB gets no jobs.
