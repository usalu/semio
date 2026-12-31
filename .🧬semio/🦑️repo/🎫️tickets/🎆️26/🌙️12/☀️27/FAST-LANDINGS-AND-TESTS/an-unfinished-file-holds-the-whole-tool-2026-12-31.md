# Must one unfinished file keep a whole Mac on this morning's tool?

31 December, evening. Reading only. Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`; **P** = `🏗️build/🏛️sealed/📤️promotion/🟦️.ts`, **D** = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`.

**No Mac is held by an unfinished file today.** g1-m11's failure record (17:04) names `capture.ts:3:1`; `worker-readiness` reports that this line finds its name since the snapshot stage that landed at 17:08:32 (the landing time I READ, the rest is theirs). What holds g1-m11, like g1-m15 and g1-m16, is memory. The question of this page stays as a general one.

## What held the three Macs

READ: a taking over first asks for 256 MB as class `tooling` (`🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts:141`, `🔣️.json:91`). While the host swaps hard, every new request is refused whatever its size (D:879, D:945; the conditions D:822-826, numbers in `🏗️build/🔣️policy.json` under `swap`). The promotion failure record is written only by a failed run with output lines, and removed only by a success (`…/🛰️sidecar/🚦️ready/🍽️serving/🟦️.ts:81-85`): a giving up for memory leaves none.

MEASURED (published files, 19:25):

| Mac | `tooling` requests of 256 MB waiting | swap used | swapping out | free |
|---|---|---|---|---|
| g1-m11 | 3, 230-410 s, `swap` | 14.0 GB | 95 MB/s | 2.8 GB |
| g1-m15 | 1, 142 s, `memory` | 7.9 GB | 50 MB/s | 3.0 GB |
| g1-m16 | 1, 269 s, `swap` | 5.6 GB | 119 MB/s | 2.8 GB |

SEEN BY `worker-readiness`, not by me: from 19:22 to 19:25 the 256 MB requests of g1-m15 and g1-m16 waited with `swap`; g1-m11's log shows 256 MB first, then growth to 775 or 863 MB, never given, cancelled at 19:09. A restart of `ready` or `graph` ends its waiting `tooling` request, which starts again at the back (g1-m16: role new at 19:19:56, request new at 19:20:54); `background` requests survive a restart.

MEASURED (`memory.json`, `daemons`, 19:31): `fseventsd` of macOS holds 19.5 GB on g1-m11, 15.4 GB on g1-m15 and 12.3 GB on g1-m16, swapped part included; each entry says its restart was refused. The `others` list shows resident memory only and hides this.

CONCLUDED: the large requests at the head of the line are not the cause; the swap stop is. What fills these three Macs is `fseventsd`. The sync is not the cause: `worker-readiness` reports 2.5 to 4.6 GB for `replica` on all Macs, the healthy ones too.

Why `fseventsd` grows on these three is **open**. SEEN BY `worker-readiness` in the published records of 15 Macs (19:40): ruled out are the sync's repeated copies (g1-m18 and g1-m21 copy the most and are healthy, g1-m11 sends nothing and is worst), the time since the last start, the ChatGPT app and the number of our scripts. INFERRED only, likely: one program watches the tree and does not fetch its events.

## The general question

READ:

- A promotion captures *this Mac's own tree*, unsent edits included (`🏛️sealed/README.md:7`, `:9`), and checks it as a whole (P:616, `README.md:9`).
- The code can already go around a bad file: a syntax error is taken at its last proven bytes (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts:375`), a missing import likewise (`:368`), a refused file falls back until the closure fits (P:626-640).
- The worker demands the current tree, which switches all three off (P:584, P:586, P:625; `🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts:311`), because exit 0 is taken as proof "that the installed tools ARE the live tree" (`README.md:12`). The first blocked kernel stops all (`🏛️sealed/✅️verification/🏃️promote/🟦️.ts:53`, `:64`).

CONCLUDED: one unfinished file need not hold the whole tool. A Mac's tool is a mix already: every unsent edit that passes the checks is in it.

| Way | Change | Risk | A test shows |
|---|---|---|---|
| 1. The fleet's text in place of the own one that does not fit | a new source of bytes on that Mac (today only its tree and proven snapshots, P:577) | the author's edit appears without effect; a second way to choose bytes | the snapshot holds the fleet's sum, the file on disk is untouched, the author is told; a broken fleet text still blocks |
| 2. Last proven text, in the worker's renewal only, only for never-sent files | the promotion learns which files are unsent and marks the result "not exact" | exit 0 of a renewal means less; the fallback may hold landed files of the same group (`🛟️last-proven/🟦️.ts:32`), which must refuse | own broken file held and the rest new; a broken landed file blocks; a landed file held back blocks; the gate still refuses; never reads as exact |
| 3. Strictness as it is, shorter blocks | publish every refusing file whole, and which are the Mac's own | none to a check; the Mac waits for its author | path, full reason and "own, unsent" are in the record |

## Recommendations

1. Cure the swapping, whose cause on these three is `fseventsd` (why it grows there is open; the coordinating session has asked the user to end it on g1-m16 alone, and macOS starts it again), not the guard; letting the small request past the swap stop would weaken a protection, and the coordinating session has **rejected** it (not weakened, not for 256 MB either, and nobody prepares it).
2. A giving up for lack of memory shall leave a record, with the reason, the class, the MB asked and how long it waited.
3. For the general question, from the code: way 3's report first, then way 2, only with "held or left out = own unsent, nothing else" and a mark no reader can take for exact, and after the owner of the tool agreed.

Not known: whether way 2 works on a real Mac; whether the sync can give a Mac the fleet's text of one file (I did not read it).
