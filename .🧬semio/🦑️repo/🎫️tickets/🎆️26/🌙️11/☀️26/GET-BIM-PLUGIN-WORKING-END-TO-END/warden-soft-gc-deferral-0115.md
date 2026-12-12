# Warden discretionary disk reclaim deferral

The Warden passes its last fresh enforced memory-hold decision to the disk controller. Before the first sample, or if its previous decision is stale or future-dated, it conservatively defers discretionary work. A fresh calm decision resumes ordinary scheduling. Under hold, the controller defers new soft host reclaim and soft image/compaction work only when there is no pending owned disk-relief need. It continues sampling, logs transitions once in English and German, and leaves the existing status wire states intact. It does not mark deferred work completed or futile and does not interrupt an existing job. Hard host bytes including image lookahead, hard inodes, hard image recovery and pending relief proceed under existing admission and ownership. No thresholds, admission gates or hard escalation rules were lowered. The separate orphan sweep is unchanged.

The initial implementation introduced a new `gc.state` value; independently sealed old readers then returned `disk: null` after normal Warden source rollover. This was corrected by retaining the existing state enum and reporting transitions through the Warden log. An observed first-tick soft compaction then led to the conservative initial/stale-sample change. Existing in-flight reclaim was not signalled.

Red focused run `20261211T011233074Z-15826-v0650o`; final controller, mounted Warden and existing disk policy suite `20261211T011734638Z-20653-441txv` passed 47 tests, 700 assertions. Neutral cases were checked with Ajv and SQLite; existing disk suites also use independent Python arithmetic. Hard host/inode/image/effective floor, pending demand, in-progress job continuity, hold-clear and first/fresh/stale/observe mounted-loop wiring were covered. No explicit Warden restart, deploy, process signal or live reclaim was performed. The source-digest owner automatically rolled over during work; active generation and old-reader status require separate observation.

## SHA-256

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts`: `71beaf4c58415dceae9671db48313643f9422608d85b97c683ba168b22c12e2f`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json`: `92cd2e342b944aaad12ced7cb617ee7dc3baaf44a80f3aec81c8abeb25a2b03a`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts`: `8c10998d156ec1bceee250c95d108c4c04f161008a104f658e9c53d478aa9d4c`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🟦️.ts`: `b29b609bc4fa23673a6eddb36d89a4b9fc5f584d8f6282e86e43048c3d0b5edf`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/💽️memory-deferral.test.ts`: `2e58b54150604b4eadb6666889f06715d82c56ae89d8d070cd2eb73a9fc7f97e`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🧫️fixtures/💽️memory-deferral.json`: `6faedecdaab3e6ce19023f4d2e994e9f143b86bca2b25f9039163513cd608f39`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🧬️schema/💽️memory-deferral.json`: `de860e8276d9033db8b04d1e3382b8918d636b958aaec2f319d179d67c7a09ca`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`: `7400d49ef22626e5204bf3858f02088119b95d5dd310c516ae9556ee7a9065fb`
