# Guard, first hour of observing (24 December, 01:49–02:49): do not switch to hold

| Criterion | Result |
|---|---|
| ≥ 200 changes | met: 12017 (10402 of them on m21) |
| Cost < 2 % of a core | **failed**: m21 47 % on average, about 95 % during a wave of some 2000 changed files a minute from 02:42; hub 0.16, m14 0.56, m16 1.08, m17 0.16, m22 0.18 |
| No would-hold on a complete change | **failed**: names under `🤖️generated` that each machine builds itself; a string literal in a Rust test read as a path (`🗣️dsl/🧪️tests/🧪️carrier-record-lists`, missing-half detector) |
| Every would-hold truly absent (sample) | not done: the two failures above decide it |

Real cases it saw: puzzle `📇️routes` without `🔀️hubs` (complete after 159–248 s); trinity expression-language vectors and energy export serializers still absent after 15 minutes.

**Not observed:** logs exist only on the hub and m14, m16, m17, m21, m22. m01, m02, m07, m08, m10, m11, m12, m15, m18 and m20 have no log, although m02 and m18 hold the stage's files, so the guard is apparently not running there. m09 and m19 are not in the mesh roster. **m18 is on the hold list.** The hub's `openPaths` is 87, m21's 90.

**Fix staged** (`~/.local/share/semio/change-guard-budget-stage`, 40 tests green, no type check): at most 1.2 s of processor time per minute (2 %), 8 files at a time, the rest counted as `skipped`; `🤖️generated` names ignored. Open: the string-literal false alarm (detector), why the guard does not run on ten machines.

**03:27, after the fix landed (03:20):** not verified. m21 had not received the new files, so its guard still ran the old code; its cost had fallen to 0.2 % because the wave was over (100 % at 03:07–03:10).
