# The work of m03 on the memory gate

28 December 2026. Read and compared only; nothing run, built or taken over. "Test" means a test file exists, not that it is green.

**Short:** it is real, mostly complete work, and in several places better than live. Live even has tests and native halves whose missing part is in the work of m03. **None of its features needs a new ledger format.** Port by hand; do not copy files (live has moved on).

**How "their own" was found.** No file of the copy equals the commit of 20, 21, 22 or 23 December, so there is no single base. Counted as theirs: lines found in no commit of 20 to 28 December and not in live. Older text that live has since replaced can slip into that. Of the set-aside folder, most files are dated before the 23 December copy and name other machines as origin; its schema says 10 and lacks the new fields. So "second wins" would drop work there: for those files I also read the 23 December copy. The set-aside decision file of 24 December is almost the same as in the copy.

## What it does, and how it compares

| Feature of m03 (why) | State in m03 | Live / our stages | Better |
|---|---|---|---|
| **Services do not count as "soon free"**; a request blocked by them is refused after 30 min in total, with holders named (else it waits for ever) | schema, policy, TypeScript, Rust, texts en/de, test | **Half:** native side and tests are there; no TypeScript, no schema field, no policy value, so it never refuses. Live's `⏲️service-held` test imports functions that do not exist | **m03** |
| **Unbooked runs charged soon with what they hold** (`adoptedAfterMilliseconds` 30 s instead of 10 min, or 2 min without children) | TS, Rust, Python, test `🎈️unadmitted-charge` | not there. Live keeps at least 1,024 MB for a young claim holding 90 MB; m03 charges about 180 | **m03**, but the gain lasts only minutes per run (figures from their test) |
| **Unreadable footprint:** charge the larger of booking and last size; TypeScript holder now marks the failed reading | TS (+ Rust per their note), test | live charges only the booking and its TypeScript never marks it: a grown tree is undercharged | **m03** |
| **Idle unbooked trees lose their claim** (live: only orphans without children) | TS, test | not in live | open: saves memory, but see collisions |
| **Unreachable time** is not reset by one lucky sample (`reachableHoldMilliseconds` 10 s) | TS, Rust, test | live resets at once | **m03** |
| **Offloadable builds** take the reduced start at once | schema, TS, Rust, test | live has the test files, I found no code for it | **m03** |
| **Warden start:** a failed start records why, backs off, is said by the next admission; runs from a sealed copy if live code does not load | TS, 3 test files; needs exports that moved in live | not in live | **m03** |
| **Messages:** pressure in words, "N MB short", singular/plural, warden hold vs. uncovered pressure | schema, TS, Rust, tests | live lacks them; live test `warden-admission` imports the missing `hostWardenUncoveredPressureV1` | **m03** |
| **Funded plan / mandatory shrink** | TS | live test `💰️funded-plan` imports both, live has neither | **m03** |
| **Compile cold price** from the lines of the unit's own modules (not of all packages sharing its folder); peaks marked "measured" or "forecast" | TS, Rust, schema, tests (`📏️lines`) | live instead separates check from link peaks. Both useful, same lines | both; merge |
| **Cancelled runs teach a lower bound** (`atLeast`), small learned record | TS, Rust, tests; `learned_peak`, `learn_as` have no caller in these folders | live learns a lower bound at a warden cancel by another route | about equal; theirs covers more cases |
| **Failed host sample refuses admission** (`🚱️unavailable-sample`) | test | live already does it; only the test is missing | equal |
| **Boot identity** survives a wall clock step (`identityProven`) | TS, test; no Rust | live has `startSeen` plus a boot anchor | **live** |
| **Gate folder** as its own module (`🗂️directory`) | used | tidying only | equal |
| **Ledger format 11 with a safe raise:** writers write what the installed native reader reads (`reader.json`, written by install) | complete: TS, Rust, install, tests | live has `hostGrantWriteFormatV1` / `grant_write_format` **without any caller**. `capacity-newer-row-stage` solves the other half | see below |
| **Command:** all refusals in one en/de file, typed refusals, status printed in pieces within a byte limit | Rust, tests | not in live | likely m03; Rust not reviewed in depth |
| **Disk** (not the memory gate): room warnings, cleanup of old fallback builds, offline collection, inode admission | TS, tests | `diskInodeAdmissionV1` has a live test without code | not compared further |

## Does anything need number 11?

**No.** The grant row of m03 has the same 43 fields, required list and `priority` values as live; the waiter row the same 11. New: `offloadable` in the request (a waiter row carries it), `atLeast` in an estimate sample, `identityProven` as a function input, policy fields, texts, two file names. All are optional additions. The 11 answers the red test for December's `footprintUnknown` and `lent`. m03 also raises `oldestGrantFormat` to 10.

- Under our rule all of it keeps the number. Only `offloadable` needs care until old readers ignore unknown fields.
- **Their safe raise is not enough alone:** it protects the installed native reader, not running TypeScript processes. m03 still refuses a newer row (same lines as live). It is safe only after `capacity-newer-row-stage`.

## If our waiting stages land first

| Stage | Collision | Lost or broken |
|---|---|---|
| `capacity-newer-row-stage` | admission loop of `🎫️gate/🟦️.ts` (the refusal lines), `foreignHostGrantV1` (new inputs), `📖️status`, schema texts, `🪤️foreign-row` tests | nothing lost. A later 12 changes the "newer = 11" vectors |
| `warden-names-unbooked-stage` | `🛡️warden/🔁️loop`: imports, port and option types | **meaning:** it takes a claim as "booked". m03 drops claims of idle trees, so an idle server could be named unbooked. Decide before both are in |
| `sealed-publication-…-stage` | no shared file inside the gate folders | none seen |

## Proposal (most useful first)

| # | Part of m03 | Place in `one-memory-booking.md` | Size | Risk |
|---|---|---|---|---|
| 1 | Services limit: TypeScript, schema, policy, texts | 2b (long waits) | medium | medium: new refusals |
| 2 | Early measured charge for unbooked runs; unreadable footprint | 3a | small | low |
| 3 | Missing code behind red live tests: funded plan, uncovered warden pressure, inode admission | before 1c | medium | low |
| 4 | Warden start failures and launcher | before 3b (3b needs a running warden) | medium | medium |
| 5 | Unreachable clock with hold time | 2b | small | low |
| 6 | Cold price from own modules, "measured/forecast" | 1c, then 1d (needs a new native program) | large | medium |
| 7 | Offloadable | 2b | medium | low to medium |
| 8 | Writer follows the installed reader | only before a change of meaning, then to 12, never 11 | medium | high |

## Who wrote it

No name, and no ticket name in a docstring. The copy also holds the ticket `☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST`, with `capacity-grant-format-safe-raise.patch`, `ports/unadmitted-charge/` and `integration-order.md`. That file reports parts as "LIVE" (on their machine) on 22 December and uses short agent names (`aba5`, `ab58`, `a751`, `aadd8`) and a "coordinator". Worth asking the owner of that ticket.

## Not checked

Nothing run or compiled. Rust was read only in part, so "TS and Rust agree" means both have the feature, not the same results. Code outside the two `🌡️host-capacity` folders (broker, sealed tools, identity, install) was not compared. Callers outside those folders were not searched. Seen on the side: live holds a stray `📏️decision/🎫️queue/🦀️.rs.orig`.
