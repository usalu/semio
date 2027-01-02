# What a waiting call really is (1 January 2027, 18:00 to 18:15)

Asked by the coordinating session: the real picture before any line of code.

**Sources.** Macs: the published waiters (`waiters.json`), which name operation, number of programs, memory and waiting time, but neither the programs nor who started them. The mesh has no process list by design, and the published process tree holds only the twelve busiest. Hub: whole process trees of calls I started myself, against a full machine in a capacity folder of my own. So the match between the two is by number of programs and memory. It is NOT seen on a Mac.

## Correction, 18:25: the first line is NOT explained yet
I had written "most likely `repo test-rust`" for the large `cargo` calls. That does not hold:
- `test-rust` asks for 1,536 MB. Of the 11 large `cargo` calls looked at on m10, m15 and m21, none does: they want 7,680 or 7,998 (four), 3,584 or 3,725 (three), 791 to 1,117 and 579.
- The count of programs climbs from the waiting one through EVERY `bun` and `repo` above it (`⏳️published-waiters/🟦️.ts`). Five programs can be the front door, but also a script of the repository (`repo ./📜️script.ts …`) that calls `repo cargo`.
What is sure: `repo cargo` by itself is one program of 20 to 41 MB; the other 200 to 350 MB stand ABOVE it and wait for it. Which programs they are cannot be read from what is published.

Why `test-rust` goes through the door at all is settled: every ordinary call does. Only `--no-merge` (or an internal form) is taken by the native program (`🦀️test-rust/⌨️command/🦀️.rs`, last line of `paths`). Installed versions have nothing to do with it. Same call, full machine: native 49 MB, over the door 200 to 206, and 295 once the `cargo` below it waits.

**Smallest next step for the first line:** let the Macs publish for each waiting call which commands stand above it (`repo cargo check`, `door`, `script.ts …`; words only, no paths). A few lines in the publication, no change to any waiting. After that the table says it by itself.

## Table by kind, 18:09 (76 calls, 14,850 MB; 54 listed with 11,628 MB, because a Mac publishes at most 16)
| Kind | Calls | MB each | MB in all | Younger than 1 h | What it most likely is (tree seen on the hub) |
|---|---|---|---|---|---|
| `cargo`, 4 and more programs | 14 | 245 to 491 | 4,363 | 3 | NOT KNOWN, see the correction. One tree of that shape, seen on the hub: `repo test-rust` through the front door: native 6, trampoline 91, sealed door 21, kernel 150, and below them the native `repo cargo` that waits, 27. Together 295 |
| `cargo-growth`, running builds that want more | 2 | 1,132 and 1,514 | 2,646 | 2 | a build at work; its memory is used, not wasted by waiting |
| `command`, 1 to 3 programs, no label | 16 | 10 to 356 | 1,398 | 8 | mixed; the small ones are native `capacity run` (3 programs, 20) |
| `tool-query`, 4 and more | 3 | 295 to 465 | 1,088 | 2 | not looked up |
| `command`, 4 and more, no label | 3 | 299 to 455 | 1,054 | 0 | `test-file`, `typecheck` and `tools verify` look like this on the hub: 206 to 228 in 3 to 4 programs |
| `interactive-service` | 3 | 118 to 138 | 380 | 1 | MCP servers that serve meanwhile; only their booking waits |
| `command`, `stage:catalog` | 4 | 73 to 85 | 325 | 1 | a readiness stage |
| `graph-plan` | 1 | 248 | 248 | 1 | the graph service |
| `cargo`, 1 to 3 programs | 6 | 11 to 27 | 102 | 0 | native `repo cargo` or native `test-rust` |

g1-m14 had no waiting call, g1-m18 two to four small ones. The load sits on g1-m21, m15, m10 and m16.

## Where a `cargo` of 5 programs differs from one of 20 to 41 MB
Not in Cargo, but in who stands above it. `repo cargo` always waits natively. `repo test-rust` does too when the native program takes it: 3 programs, 56 MB. An ordinary `test-rust` goes through the front door, whose four programs then only stand as parents above the native `repo cargo`: 295 MB for the same wait.

## The three largest lines and the smallest cure
| Line | Smallest cure | First test, for real |
|---|---|---|
| `cargo` with programs above it, about 4.4 GB | publish what stands above it; then decide | the same table one hour later, with names |
| `test-file`, `typecheck` at the door, about 1 GB | NOT two words in the list, see below | one `test-file` with a full machine: 219 MB in 4 programs today |
| `tool-query`, about 1.1 GB | not known yet; first look up what it is | its tree |

Waiting outside (landed, switched off) cannot help the first line: the request waits in a program BELOW the door, and the door may only leave when it waits itself.

## Why `test-file` does not go outside (18:40)
Tried in a copy with both words in the list: it waited its full minute in place. The reason, read in the code: commands that work on a snapshot of the sources take that snapshot first, and the front door does it BEFORE the wrapper that allows waiting outside (`🚪️door/🏃️main`: `runBuildDoorV1` with `snapshot` comes before `runBuildWithRestartV1`). Their first request, "snapshot preparation" with 768 MB, therefore always waits in place. This holds for every command in the list of the snapshot (`📸️snapshot/🔣️.json`): `cargo`, `test-file`, `typecheck`, `test`, `run`, `run-many`. So of what has landed switched off, only commands without a snapshot, or the later requests of the others, can use it. Mending it means allowing the wait outside around the whole door, not a word in a list.

## Beside the question, but larger on most Macs
The replica (the native sync) holds 2.7 to 5.0 GB on every running 16-GB Mac: m18 4,961, m07 3,619, m21 3,610, m16 3,515, m10 3,226, m14 3,137, m15 3,086, m17 2,657 (18:03). One program, always there, a fifth to a third of the machine; up for 68 to 200 hours. On the hub 2,735 after 6 hours. Whether it needs that much or grows over time has not been looked at. All waiting calls of a Mac reach that only on m21.
`fseventsd`, a part of macOS, holds 1.2 to 5.1 GB on five of them.
