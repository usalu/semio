# Draw wasm-opt fleet proof

The materialized unoptimized core has 191,019,048 bytes. The local prepared wasm-opt SHA-256 was fa49ec32a92b72b368b66f8f19d84e9adffeef002449e6a07cd95a3ed2612b41, matching the scheduler's advertised worker tool digest. The production plugin optimizer policy supplied the exact arguments; the signed offload command requested 6,598 MB and wrote only to ticket-generated output.

The first attempt returned local / no-endpoint because the lightweight invocation lacked SEMIO_WORKSPACE_ROOT. The second supplied the actual workspace identity; cache endpoint reachability was recorded, but the operation returned local / infrastructure / upload after the production 120-second upload limit. Scheduler status during the attempt showed g1-server with matching tool and headroom, with zero executing actions. No optimized output was produced, and no publication or receipt was made. This does not establish whether the worker can optimize the core after a successful upload.

The input script draw-wasm-opt-proof.ts retains the exact request. No fallback local optimizer or competing component build ran.
