# Would the change-set stages have held g1-m11's change of 11:12:24?

**Correction, 11:58: most probably not.** The first run below assumed that the daemon names the missing file as unsent. It writes at most five paths into `held-puts.json` (`📜️engine-history/🦀️.rs`, `keep_held_puts`: `take(5)`), sorted by path, and `✏️s/…` sorts before `🧰️…`. g1-m11 had about a hundred new files waiting, most of them Excel fixtures below `✏️s`. With such a list (`roster-turn-capped-list.ts`) the guard sees the file as present and **all four cases leave**, with the stages as well.

Not read: the real list of g1-m11 (protected). The table below holds only where at most five files wait.

Repair, before any machine is switched to hold: the guard must take "is it out?" from the journals instead of from this list. A file whose present content no journal has counts for the others as its last published version, or as absent; an importer waits until the journal shows the content it needs, new files leave first. That also closes the hole of files saved together, and the case of 11:40 (changed files that had not left yet). Open point: the journal index reaches back six hours, so an older file changed now must not be mistaken for a new one.

Method: `roster-turn.ts` runs the real guard turn over the journal's bytes of g1-m11 (importer, its imports from live) with the new file listed as unsent by the daemon. Switched to hold in the run.

| Importer and missing file | New file first, importer minutes later | Both saved together |
|---|---|---|
| `📥️installation/🟦️.ts`, `📇️roster/🔣️.json` | stages: held; guard on live: held | stages: held; guard on live: leaves |
| `🧩️module-loader/🟦️.ts`, `detached-retirement.ts` | stages: held; guard on live: held | stages: **leaves**; guard on live: leaves |

Real order on g1-m11 (file times): roster 10:50:25; `detached-retirement.ts` 11:04:49, `module-loader` 11:11:51. The save time of the sent `installation` version is not known (changed again at 11:17:33).

- The switch on live is `observe` for g1-m21 and g1-m18; g1-m11 is not in it. Landing the stages alone would have held nothing.
- Only the importers and what refers to them wait, not all 33 files of the daemon's set. They wait until the new file has gone out, which the guard cannot cause: that needs the new daemon binary.
- Hole: a new source file saved together with its importer counts as present although the daemon keeps it back. To fix in `set-closure-stage` with a test of exactly this case, before anyone switches to hold.
- Inferred, not read: that g1-m11's daemon listed the two files as kept back (`held-puts.json` is protected); they never arrived.

# Second case: g1-m22 applied a complete set of g1-m11 by half (reported by worker-readiness, 11:50)

- Set `1798362601208-000000-g1-m11`: 36 of 36 members are in the journal (10:10:01 to 10:19:42); the engines file is member 30, `playground-targets` member 34.
- g1-m22 wrote `playground-targets` at 10:44:28, when the set was 34 minutes old; at 11:52 the engines file still had the old bytes (fc663bf3).
- Rule in the live source (`🎣️tiers/🦀️.rs`, `set_verdict`): a set older than `horizonSeconds` (900) is released before anything else is looked at, and its members then land one by one. A worker that is more than 15 minutes behind therefore gets every set in parts. An incomplete set is also given up after `abandonSeconds` (300).
- Inferred: that the installed binary has the same rule (its source was not read; the times fit).
