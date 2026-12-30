# WASM package receipt publication

The shared Wasm build provider records the entire staged products package directory, including `.semio-artifact.json`, using the existing store receipt writer and the products partition alias. Recording occurs while the products lease is held; consumer and recheck ordering remains unchanged. The task receipt is settled only after successful task completion. Target arguments are unchanged.

A neutral fixture, checked with SQLite and the receipt verifier, verifies that package content and the artifact manifest are covered and that manifest changes invalidate the receipt. The fixture and existing publication/source tests passed 7 tests, 53 assertions, receipt `20261226T234626273Z-89178-wwn21g`. No native build or fleet dispatch was started.
