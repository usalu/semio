# CAD Wasm and dependent waiters

The live fresh Wasm owner 73315 holds the normal admitted Cargo route. Its descendant 27586 is running in the immutable snapshot loader after the scheduler and Cargo orchestration admissions. The log has entered `cargo:planning-capture` and `cargo:unit-metadata`; no final Cargo or rustc child or component receipt was observed. The follower 74180 still waits for the warm owner. The observed root filesystem had approximately 20 GiB available; the latest log did not show a new disk refusal.

Lock watcher 62497 recorded the Hub metadata attempt as refused (exit 1, no metadata, changed live source inventory) and advanced to the separately owned Stdio metadata command, whose log still updates. Stdio descriptor watcher 63447 waits for 62497; menu watcher 64240 waits for both. The Hub terminal alone therefore does not release either dependent watcher. No new work was submitted.
