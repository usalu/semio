# EN 1993 Case Fixture Reconciliation

A continuing replica wave removed required empty `cases` fields from 27 before and after mutation snapshots. Each repaired fixture was compared with its retained conflict copy after SHA-256 verification; every other JSON value matched. Only the missing field was inserted. No candidates had divergent content during this pass. The exact paths appear in run 20261211T031553195Z-10357-f8mvom.

The full case projection contract passed for 733 before, 733 after and 717 diff fixtures with no missing or invalid values, run 20261211T031630475Z-11443-qmofa6. Subsequent replica writes can create new regressions.
