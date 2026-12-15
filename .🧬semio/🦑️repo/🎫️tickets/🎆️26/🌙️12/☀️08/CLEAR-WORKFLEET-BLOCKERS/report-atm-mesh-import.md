# Live case: mesh.mjs reached m13 and m17 without its new detach folder (lane ATM, read-only)

## What the journal shows
Origin g1-server, segment 000000001466, one publish window within 130 ms (hlc 1797291123251 to 1797291123380), no `set` mark on any line (zero marks in the segment):
- 123251 put `.../🏃️process/💿️image-detach/🟨️.mjs` (new, base null)
- 123263 put `.../sidecars/🕸️mesh/🛡️detach/🟨️.mjs` (new, base null)
- 123340 put `.../sidecars/🕸️mesh/🟨️.mjs` (edit, imports the new folder)
- 123344 put `.../fixed-images/🛡️detach/🟨️.mjs` (new)
- 123380 put `.../fixed-images/🟨️.mjs` (edit)
So the import and its target were NOT published as separate sets or windows: they sit in one window, two seconds before the next event, but unmarked, because g1-server and g1-m13 both advertise protocol 3 (fleet reads sets only at protocol 4) and the Rust publisher has no marking yet.

## Why the importer arrived first
All of these are source files, so apply class 0; inside a class the order is newest first (`applyOrderV1`). The importer (123340) is newer than its new target (123263) and is applied first. Any process that loads the file between the two applies, or between two turns of a bounded or held round, sees the import without the folder: the gate crashed with `Cannot find module`.

## Would the grouping draft have grouped them
Yes, once the fleet reads protocol 4: `set_plan` over the 5 puts of this window gives one set of 5 (2 to 256 members), landing all-or-none, so no reader sees the importer without its target. Today it changes nothing: `fleet_reads_sets()` stays false while any live origin is at protocol 3.

## Extension of the grouping rule: not recommended
"A file and the new files it imports travel as one set" needs an import graph at publish (language specific, runs on every save) and still fails when the target is saved in an earlier window (a separate set that can land second on a slow receiver). The window rule already covers the same-window case, which is the observed one.

## Proposed rule instead (receiver side, works at protocol 3 and for unmarked windows)
Within an apply class, paths the receiver has never applied (creates) go before edits of known paths, then newest first. An importee that is new always lands before the edit that imports it. This is a tiers vector change (apply-class order: key `(edit, newest first)`), twinned in `applyOrderV1` (new hint `created(id)`) and Rust `apply_class` ordering in engine-follow; closure files, so draft after LANDED: vector rows (new + edit in the same window, order must be new first), Python oracle row, TS test with two files, Rust scenario with the same two files. Not drafted in code yet: it changes the order of every apply round, so it needs the full engine suite after LANDED, not a quick patch.

## Correction and what keeps `fleet_reads_sets()` false (2026-12-15, read-only on the live store)
- Correction: the newest-first order (`applyOrderV1`) is used only for queues above 4000 paths in TS; the real race is that one apply round runs its creations concurrently (`pool`), so an importer can be written before its new target in any round. The wave split (`createdBeforeEditsV1`, TS, live, tests green, negative control red) makes the new paths land first.
- Liveness today (attest.json age in hours, protocol.json): m01 10 h p3, m02 0 p2, m03 0 p2, m04 0 p2, m05 27 p3, m06 0 p2, m07 0 p2, m08 0 p2, m09 none, m10 0 p2, m11 0 p2, m12 0 p2, m13 0 p3, m14 0 p2, m15 0 p3, m16 0 p2, m17 0 none, m18 0 p2, m19 152 p2 (still inside 7 days), m20 0 none, g1-server 0 p3. Retired machines (retired.json) keep refreshing attest.json, so the 7-day attest rule counts every one of them as live, and the lowest protocol is 1 to 3. Sets can not switch on while this holds.
- Why not simply ignore retired or parked origins: a retired replica is receive-only but still reads every journal, and the event parser is strict (count-based shape): a marked line from an origin that is not at protocol 4 is an invalid event for that reader. Ignoring them would feed marks to readers that reject them. The blocking is correct; the fix is to get the running readers to protocol 4 (code lift), or to stop them. A stopped replica stops attesting and leaves the live set after 7 days; an explicit roster file (`parked.json` written by the operator, honoured by `fleetProtocolV1` and `fleet_reads_sets`) would shorten that, but it is a policy decision for the coordinator, not drafted.
- Not needed now: no change to the liveness rule.
