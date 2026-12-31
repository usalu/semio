# 🚰️ A far head is not passed for ever (stage, 30 December 2026)

Stage `a-far-head-is-not-passed-for-ever-stage`, sum `613b73cc…`, 5 files. For the main session, which lands it.

**What it changes.** Small requests may pass a large one at the head of the line that still lacks much memory. Until now they could do so without end, so a large request starved while small ones kept coming. The passing now stops after `starvedMilliseconds` (30 minutes); from then on the room that comes free is kept for the head.

**⚠️ The Rust twin is NOT COMPILED.** `📏️decision/🎫️queue/🦀️.rs` changes with it. No compiler has seen it. It belongs on tonight's list of compiles, and the installed `repo` programs decide the old way until a native release.

| Check | State, 21:36 |
|---|---|
| New test `far-head-stream` | 2 pass on the stage, 2 fail on live (by the older script) |
| Neighbours | 13 suites green (by the older script) |
| Types | no new error, 2 TypeScript files; 465 files loaded, none of them live's |
| would-promote | 0; the text has not changed since |
| Reach | clean |
| OFFICIAL line (four test files) | owed, waits for its turn at place 4 |

**Not known.** How often the rule will act on the workers: until the native release only the TypeScript side follows it.

## After the landing (30 December, 23:00 to 23:06)

**No effect shown, and no harm shown.**

- **Where it is:** live since about 22:00. It has arrived on m03, m10, m15, m16 and m18 (the five asked; the others were not). It does not act on m02, m08 and m12, which hold a version of their own of `📏️decision/🟦️.ts`. Installed `repo` programs decide the old way everywhere.
- **Waiting calls** (`waits-after-2026-12-30-2140.txt`, `waits-2026-12-30-2300.txt`): large ones median 9,258 s of 20 at 21:40, 14,144 s of 18 at 23:00; small ones 3,273 s of 28, then 1,119 s of 22. Different calls at different times: this neither proves nor refutes the rule.
- **Does it hold small calls back for nothing?** On m18 five small calls that would fit waited with the reason `queue-order` behind a `cargo` call for 8,930 MB. `far-head-harm-replay.ts` puts m18's published records through the old and the new text: same decisions, and a small call starts in both. Over 918 made-up cases the two differ in 5, all with a head of 1,500 to 2,500 MB that waited past 30 minutes. For heads from 4,500 MB on, neither text ever holds the small call.
- **Open:** who gives the reason `queue-order` on m18. Suspected, not proven: an installed program that decides with its own, older rule.
- **Limits of the replay:** eight cores, pressure `normal`, no swap and a load of 3 are assumed; the records do not carry them.
