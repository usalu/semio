# Compiler heartbeat wire

The TypeScript broker and schema had lost the Rust scheduler's heartbeat while its Cargo manifest declared `9dc0003d115f0f66fe43e9dc8a7f1ac15261aa00ed17708f24b62bc374cc9e12`. Restoring the closed `HeartbeatV1` schema and refreshing only the liveness timestamp of an admitted running unit produces exactly that digest; the memory sample and booking are unchanged. The protocol suite and watchdog suite passed together (29 tests). The managed light watchdog run separately passed 12 tests and 61 assertions.

An independently authored optional `growthRequired` headroom hint is deferred. Its earlier digest was `9455871f95dcafc6946edcabeab3d9cd5b35151c7ebf6cb7800f1896e030f6e4`; current Rust has no headroom probe consumer and its stale offload-hook test references a missing hook policy. The existing CAD admission protocol report documents that mismatch. The current retained capture uses the restored heartbeat-only contract; the optional hint was not declared recovered.
