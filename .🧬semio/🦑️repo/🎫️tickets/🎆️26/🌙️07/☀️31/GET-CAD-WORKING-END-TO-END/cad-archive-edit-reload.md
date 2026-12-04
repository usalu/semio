# CAD Edited Archive Reload Journey

`cad-archive-edit-reload-journey.ts` prepares a first-party public document persistence check against an explicitly supplied real CAD host. It opens a nonempty document, adds one object, exports the resulting nonempty archive, reloads the browser, waits for the restarted startup archive to finish, imports the saved archive via the public picker and waits for its own new ready terminal with all work complete. It requires the exact edited tree IDs and a byte-identical exported archive after restoration. English and German use the existing journey runner. This checks explicit save and import across browser reload; it does not assert autosave or shared authenticated Hub persistence.

The schema-backed neutral vectors reject no edit, a different restored identity, a nonterminal load and changed archive bytes. The law failed before its helper existed and passed afterward (one Bun test, eleven assertions), checked independently with SQLite and Ajv. The new journey passed Bun TypeScript parsing only. It has not been run in a real browser, wired into the 70-case acceptance roster, or proven compatible with a specific host instance. No browser, component build or other heavy process was launched.


## Exact private continuation integration

The existing private continuation now runs this journey once between archive cancellation and the canonical acceptance. It uses the same explicit component digest and private instance receipt, a distinct digest-and-label output directory, and the same before/after producer and stage custody checks as the other steps. The driver requires a private receipt, verifies the served component before and after the bilingual journey, checks the stage/reference across that interval, and requires exactly the expected English and German verdicts. The journey receipt name now matches its driver launcher. Existing watcher processes spawn the continuation as a later child, so this wiring applies when that child reads these files; no already-running child is retroactively changed.

The scoped continuation test failed before dispatch wiring and passed afterward: 11 tests including four-step ordering, exact receipt/digest/label forwarding and private-only route selection. Three existing post-custody tests also passed. No browser, continuation or component build was started by this change; the new journey remains an unproven runtime acceptance until its actual child completes.


## Remount identity and archive audit

The imported archive creates a new application instance. Tree DOM ids come from a surface/key or transient node fallback and are not an authoritative document identity, so the journey now compares per-pane rendered CAD `object.id`, position, rotation and scale, omitting selection, mesh and other presentation fields. CAD’s shared world serializer projects those fields from `CadObject`; the geometry schema persists the same object id and transform in its model element. Duplicate IDs within a pane, invalid placements and an empty baseline are refused. This remains a visible-object witness, not a proof of hidden document state.

The archive wrapper encoder writes version, parent pack, SPR and members without timestamp metadata, but that does not prove a new instance will re-export identical internal pack/SPR bytes. The reload-import journey therefore records both archive hashes diagnostically and no longer requires equal bytes. The distinct same-instance cancellation law retains its byte-preservation check. The new neutral refusal/acceptance vectors use SQLite and Ajv; focused Bun tests passed 2 tests and 16 assertions, and the 11 continuation tests passed. No browser ran.


## Browser and parent deadlines

The private driver previously allowed 900 seconds for both languages, although each language separately admits two 300-second ready beacons, two 240-second document waits, and bounded navigation, import, startup and export phases. A legitimate sequence within those individual limits could be cut short by the enclosing browser timeout. The reload journey alone now has a 3,600-second browser bound: 3,160 seconds of explicitly enumerated two-language phases plus 440 seconds for interface overhead. Other journeys retain 900 seconds.

The already-running follower funds the entire continuation for 30,000 seconds. The continuation now has a shared 29,400-second monotonic limit, reserving 600 seconds for launcher and cleanup, and gives each of its five sequential child owners at most its existing 7,200 seconds or the time remaining, whichever is less. Capacity admission, host startup, custody checks and browser work all consume the same child bound, so a long queue can still shorten the time available; the code does not promise all phase maxima simultaneously. The newly spawned continuation reads this limit, while already-loaded processes are unchanged.

The focused suite failed before the scoped deadlines and passed 13 tests afterward. Neutral phase vectors were checked with SQLite and schema-validated by Ajv. No browser, continuation or build was launched.
