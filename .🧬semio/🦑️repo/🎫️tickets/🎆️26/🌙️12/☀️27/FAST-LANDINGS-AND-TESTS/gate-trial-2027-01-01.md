# The gate's trial with the switch on: taken over from change-sets, 1 January 2027, 06:15

The plan is `../LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/real-trial-with-the-switch-on.md` (parts A to D, when to stop, way back). Here only what has changed or is decided since.

- **When:** after the round of the day and the whole graph read. Hub first, then g1-m10, then g1-m16, each only by the coordinating session's word.
- **Before it:** `gate-rest-2` (178fe73d) live in two landings, the hub's tool promoted. Repeat part A once: `sh switch-day-cases.sh --dry --stage=gate-rest-2-stage`.
- **The cause of the hub's repeats is known** (change-sets, 06:42): the hub's healer sends live's manifests again every five minutes for Macs that do not receive. Concerned are only `Cargo.toml`, `Cargo.lock`, `package.json`, `📋️project.json`; harm only when an author sends a new one in the same second. So after each set that holds one of these four: `received-sent-again.py`. Its record: store `v1/fleet/heal`, action `sweep-worker-disk`.
- **The set with a real compile:** NOT lowpoly: its lock lacks eight outside packages (live-is-whole, 06:33). First choice now `norm-deferred-work-only` (6 files, change-sets' folder, g1-m08's bytes): `🧵️job` names the new module `🌙️deferred`, `🪙️budget` and `🎟️work` call what `👁️progress` brings; one crate, `semio-framework-job`; wanted on live. Still needs: whole-58 green, the yes for g1-m08's text, the exposed look. If it is not there by the afternoon: live-is-whole names the next one that fits.
- **Set 0 is made** (08:55): `set-0-of-the-switch-stage` 28f058c48d66e862, two files that need each other: two new cases with raw names (`pub mod r#type;`, `mod r#type { … }`) and g1-m02's cross-check that knows them. Tried: the old check fails on the new cases, the new one passes old and new. The package's own test lies in the light line. Seen beside it, for change-sets: line 156 of `🧩️missing-half/🟦️.ts` looks for `mod name;` with `\w+`, so a plain `mod r#type;` names no file there.
- **Macs, 06:25:** all four gate steps on m14, m16, m17, m18, m20, m22. m16 has not promoted its tool since 02:03 (asked worker-readiness). m10 waits for the files of 06:03.
- **Second Mac: g1-m18 instead of g1-m16** (coordinating session, 06:41); m16 is given no memory until `fseventsd` is restarted there. So: hub, m10, m18.
- **One more case, a real one** (live-is-whole, 06:40): g1-m01 sent seven files at 06:13:37 on 1 January, among them nest 3d's `Cargo.toml` (980eb85a to 0e193479, one dependency more) without `🌎️hub/Cargo.lock`. The hub's workspace was shut for `--locked` from that second. Expected: the gate holds the set back or asks for the lock. `locks-of-a-manifest.py` says what is missing.
  The case in full: manifest 06:13:37 without its lock; a second manifest 06:50:39; the lock for both 06:57:55. Shut for 44 minutes.
- **Word of the coordinating session for the HUB is given** (08:53); g1-m10 and m18 each singly afterwards. Gate's rest live since 08:48:43. Order: agents back; part A dry; real worker good and broken; switch on the hub; set 0; D; the set with a real compile; way back if anything is off.

## What was seen

| Part | Time | Result |
|---|---|---|
| A dry, 11 cases, live's text (`gate-rest-2`) | 1 January, 08:54:49 to 08:57:21 | **11 of 11 as expected**, 157 to 169 MiB; full output `🗑️generated/switch-dry-0856.txt` |
| A morning cases, dry (`switch-morning-cases.ts`) | 1 January, 09:02 to 09:04 | **4 of 4 NOT as wanted**: each set leaves with exit 0 |

### The four faults of the morning, built as cases

| Case | After | What the gate does | Why |
|---|---|---|---|
| `named-source-left-behind`, `…-in-a-folder-…` | acoustic, energy | leaves | the laid source for the worker holds the author's unsent file too, so the compile is green |
| `member-without-manifest` | drawing's PDF writer | leaves with no check at all | a changed workspace list asks no worker |
| `list-line-missing` | puzzle 5d | leaves when the stand-in says green | a real Cargo would most likely refuse; not tried |

**So the switch stays off** until change-sets has answered (told 09:05). Limit: a stand-in answers for the worker in all four; what was seen for certain is which files are carried and that no name is missed.

## 09:44 to 09:55: the mend by change-sets' worker, tested from outside

Stages `gate-names-what-is-missing` (735b15d9b414c98c, the cheap check, usable alone) and `gate-asks-live-plus-the-set` (cd5421ef26c586cb, the worker gets live plus the set only).

| Test | Result |
|---|---|
| the four morning cases, dry | 4 of 4 held, file, line and name given; `good` leaves, `broken` holds |
| the seven real sets of the morning, each against live of the minute before | 7 of 7 stopped by the right name, under a second each |
| 339 real sets of everybody since 05:00 (every second one) | 79 stopped (23 %): module 70, lock 8, export 6, member 1, workspace-line 1 |
| were those stops right? 85 missing files followed in the journals | 8 came within a minute, 12 within ten, 15 later, 50 never until 09:52; none seen that was plainly wrong |
| the same over all of live, sent since midnight | 99 files named and missing at 09:53 (`left-behind-on-live-2027-01-01.json`) |

**How the cases came about:** the coordinating session asked that the case "manifest sent, list not" become a case of the trial. Built as it had happened, it left with exit 0; so did the other three. The older eleven cases had all been thought up by the gate's builders, and all passed. A guard has to be tried with what really went wrong, and by somebody who did not build it.

**My own mistakes in the corpus,** both found because the check disagreed with me: the wrong file for acoustic, and a crate of drawing that had been missing before the set.

## 2 January 2027, 10:18: with a real worker, g1-m18 alone, one-job passes

By the coordinating session's yes of 10:18; program `🗑️generated/gate-on-m18.py` around `switch-day-cases.sh --case=good|broken`, live's text of the gate, no stand-in.

| Case | Time | Result |
|---|---|---|
| good: two tiny crates that compile | 10:18:23, 36.7 s (45 s with the pass) | exit 0, the set left; the crate and the one that depends on it were checked |
| broken: a type error in a new file | 10:19:08, 25.6 s (30 s) | exit 1, **nothing left**: "alpha/src/extra.rs breaks the build: E0308: line 2: mismatched types. Nothing left this machine. Complete the change and publish again, or `release --reason "…"`." |

Limits: two tiny crates without outside packages, on a calm Mac; called through the command's functions with a promoted worker, not by an author through the tool; the four faults of 1 January (a file the author forgot to send) are not in these two cases, their mends `gate-names-what-is-missing` and `gate-asks-live-plus-the-set` are not live.

A first try at 10:12 was only queued: g1-m18 carried a drain mark I had not looked for. Ask for the mark before naming a Mac.
