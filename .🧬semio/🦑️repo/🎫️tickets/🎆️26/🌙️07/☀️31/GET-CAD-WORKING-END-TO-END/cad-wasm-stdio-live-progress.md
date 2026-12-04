# CAD Wasm and Stdio live progress

The frozen Wasm Cargo process 44103 and a rustc child were active. The fresh run log contained 205 completed compiler-artifact records across 123 distinct target names, all reporting `fresh:false`; no `build-finished` record was observed. These counts do not measure total completion. The exact-source follower remains waiting for the producer.

The Stdio descriptor watcher 63447 has started its single `descriptor_is_fresh` test. Its snapshot loader is active and its log continues through Cargo planning and unit metadata; no test verdict was observed. It gates the registered-surfaces test on the descriptor and source proof. The preceding Stdio locked metadata attempt returned exit 0 with metadata, but lacked a verified source witness and was correctly refused; Hub was also refused. Both live owners should continue without duplicate launches.

A later sample found original Cargo PID 44103 gone but a new Cargo child 54410 under the same live Wasm orchestrator, with a rustc wrapper. Its log contained 1,640 compiler-artifact records and no build-finished record; no typed reason for the earlier child’s disappearance was established. Compiler image reclaim was active below the soft watermark, while the owner explicitly reported that the image had room and continued. The seal promotion remained queued behind the two same-agent Cargo scheduler slots.
