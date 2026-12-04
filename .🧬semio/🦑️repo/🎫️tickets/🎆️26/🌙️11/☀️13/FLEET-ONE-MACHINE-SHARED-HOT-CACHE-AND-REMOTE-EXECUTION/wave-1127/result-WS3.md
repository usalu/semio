ready to land: /Users/ueli/semio-wave-sp/1203/WS3/stage

# WS3 Queued graph generation consumed once, headroom no longer pinned by fleet markers (12/03)
Deutsch: Die von WS2 eingereihte Graph-Generation wird genau einmal gestartet (Wartungsbesitzer des Graphen und Arbeitsbereichs-Stufe der Worker, ohne Duplikate); Leser sehen die neueste versiegelte Generation mit Abdeckungsetikett (aktuell/alt/keine) auf stderr in Englisch und Deutsch; Alter der Veröffentlichung und Aufbewahrung sind begrenzt. Die Kopfraum-Rückgewinnung zog auf g1-m13 0 von 1,01 GB, weil ein Flottenmarker (`np/<h>.json.fleet`) im Plan-Typ fehlte und die ganze Gruppe festhielt.

Queued `WS3 ... WS2,FR1,U3c,H461,H445A0c` (23 files; stacks on WS2's manifest/publication/closure-test files and FR1's ready ts, bases are those staged files).

## Queued generation (new member `📸️snapshot/🌱️queued`, schema first, en/de texts)
- `queueGenerationV1` replaces WS2's direct marker write (`manifestLabelOldV1`); `queuedPlanV1` decides none/held/wait/start (quiet 60 s, maximum wait 10 min, aged 2 h so edits cannot starve a fresh generation).
- Exactly once: `claimQueuedGenerationV1` creates the claim exclusively (`wx`) with a monotonic epoch, lease 120 s plus heartbeat; a dead owner's claim is taken over, a live one answers held. Concurrent requesters all see held/wait, never a second start.
- Consumers: graph server (`runGraph` + `runWantedServerV1` `queued` port forces the refresh when due) and the workspace stage of `🚦️ready` (waits and says so in en/de while another holds it, ends the claim sealed/failed).
- Readers (`repo show projects|graph`): `announceQueuedCoverageV1` prints coverage current/old/none and queued count. Retention: 4 sealed, 16 requests, 32 claims.

## Headroom root cause (g1-m13: 0 of 1.01 GB)
`invalidateGroup` retires a group only when every row is hashed and its kind is in the RetirementPlan `kind` enum. `fleet-marker` rows (`np/<24h>.json.fleet`) were not in the enum, so every np group with a marker was pinned (531 MB on the local store). Fix at the source: enum entry plus extracted `retirableGroupV1`; custody stays fail-closed (unhashed or unknown kinds still pin).

## Proof (real-copy mirror, 0 links, nice 10, bun)
- queued library 17/17 (plan, retention, coverage tables = hand-derived rows = Python oracle; race invariants across real child processes; starvation model).
- ready wiring 5/5 (held, wait, claimed sealed/failed, none, only the workspace stage asks).
- headroom fleet-marker groups 2/2 (hand-derived 7 groups, before/now, independent Python classifier). WS2 closure tests 11/11. `tsc`: 0 errors in touched files.

## Not run
- Real native publication test (needs ajv and native fixtures): `sealPublicationV1` is unit-proven only.
- FR1's staged ready base differs from today's live ready ts (6ab9..): FR1 needs its own restage; WS3 stacks on FR1's staged file.
