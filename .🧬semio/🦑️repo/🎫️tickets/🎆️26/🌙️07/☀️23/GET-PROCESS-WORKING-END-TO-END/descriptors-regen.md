# Descriptor regeneration (extensions + demonstrator)

Official `repo run workspace:components -- describe` was stuck (stopped by the coordinator), so the framework emission hook was used: `SEMIO_DESCRIBE_EMIT_DIR=<dir> cargo test -p <crate> descriptor_is_fresh` emits the assembled pair, which is copied into each `🧩️component/` dir, then `descriptor_is_fresh` is rerun without the env var.

Reusable: `regen-descriptors.sh [metal wood robotic concrete demonstrator]` (run under `repo capacity run --memory=4096 --cpu=2 --`). Logs in `🗑️generated/descriptors/`.

## Results (all exit 0)
| component | emit | verify (`descriptor_is_fresh`) | content change |
|---|---|---|---|
| metal, wood, robotic, concrete | 0 | 0 (1 passed) | manifest `label` string -> localized object (en/de); nothing else |
| demonstrator | 0 | 0 | example enum/default `timber-beam-joinery` -> `demo` (0 occurrences left); process-editor actions gain required args (`json`, `catalogId`, `machineId`, ...), ~677 diff lines |

Process hub pair untouched. Earlier attempts failed on a concurrent duplicate `retire_unplaced` in window-kits-rich (fixed by another worker) and on missing compiler-ingress env (script now sets `CARGO_BUILD_RUSTC=rustc` etc.).
