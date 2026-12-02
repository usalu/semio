ready to land: nothing (audit lane, no stage). Verdict: no loss found in the 4 host-capacity files, no live edit made.

# H348: audit of the H333 overlay leak (host-capacity decision, schema, gate/status, gate)

Paths below `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/`.

## Evidence used
- landings.md, every `repo land` entry 11/30 00:02-02:59 (13 landings): none lists decision, schema, gate or gate/status (grep on the entries; rollback ids in the land tool carry only landed files). So no landing touched the 4 files in the window; the H324/H327/H329 owners' landings are not affected.
- The only other writer in the window is a direct (unstaged) peer edit, ticket `🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/elastic-capacity-2026-11-30.md` (elastic reservations: `chargedHostMegabytesV1`, `hostRegrowMegabytesV1`, `riseMegabytes`, `curveMegabytes`, `placeInPlace`/`regrow` in gate, `HostGrantStatsV1` in gate/status). Its "mid-landing, export not found" outages (02:45-02:54) are the ones H327, H342, H344 and the PLAY ticket saw.
- Copies from before the leak: H339/stage/base (live gate at 01:56, base 3cd075a3...), git HEAD (11/29 14:41, frozen), later copies H342/H347 overlays (02:49-03:08).

## Per file
- gate/🟦️.ts: live (sha c3189259...) = H339's 01:56 base + exactly the SOURCING edits (import of hostRegrowMegabytesV1, curveMegabytes in the grant row, rises/previousObserved/regrowing state, rise measurement + regrow ask in the heartbeat, `placeInPlace` shared by growInPlace and regrow, `regrow`). `diff base live` shows no other hunk, no H333 content (no inheritedToken/priority code). OK, nothing lost.
- gate/📖️status/🟦️.ts: live (5bb70ff6...) = HEAD + 2 lines (HostGrantStatsV1 import and sidecar merge type), the SOURCING edit; no H333 top-mark code (readHostTopMarksV1 absent). Identical to the 02:49 copy in H347/ov. OK.
- 📏️decision/🟦️.ts: live 104415 bytes (02:54:29) = HEAD + elastic functions (hostElasticMarginMegabytesV1, elasticHostMegabytesV1, chargedHostMegabytesV1, hostRegrowMegabytesV1, riseFactor policy fields) + the `pastPeak` graph-plan booking edit (present in H333's own stage tree too, so it was live before the leak; used by tests/📌️plan-booking). No H333 content (hostPriorityOrderV1, applyHostTopMarksV1 absent). parses with bun. OK.
- 🧬️schema/🔣️.json: live 106903 bytes (02:55:08) = HEAD + memory.elastic riseFactor/riseWindowMilliseconds/curveKeepBasisPoints/regrowBasisPoints (deviationFactor removed), Request/Grant curveMegabytes, GrantStats.riseMegabytes; valid JSON; no H333 content (SEMIO_SCHEDULED_JOB, Request.inherit, priorityOrder absent). Consistent with decision and gate. OK.

## Limits
- A peer hunk made between 02:01 and 02:48 and not recorded anywhere (no landing, no ticket note, no scratch copy) cannot be seen; the HEAD diff and the 01:56 base show only the documented SOURCING hunks, so no unexplained gap exists. Typecheck of the 4 files was not run (coordinator rule); the 3 TS files parse (bun build --no-bundle), schema parses.
- H345 (publication file) and H344 (schema file) were out of scope here.

## Action
None in live. Owners of H324/H327/H329 need no re-check for these files.
