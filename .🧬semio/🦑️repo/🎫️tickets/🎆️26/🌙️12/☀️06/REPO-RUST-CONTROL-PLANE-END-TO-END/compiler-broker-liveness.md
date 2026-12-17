# Compiler Broker Liveness

The q6 producer `20261216T104645932Z-88956-t67jqg` exited 1 after the admission broker closed the running frontend compiler socket. Its log reported 1,203 seconds without a report against a 1,200-second bound. The compiler was still accumulating CPU time and reached 1,083.6 CPU seconds. The build produced no signed receipt. The source holder remains under its owner, and the archive witness retained 404 exact files.

The wrapper emitted a report only when its platform memory probe returned a sample. The broker used that report as proof of liveness. The reason the q6 sampler stopped reporting remains unverified. A new closed heartbeat updates liveness when a memory sample is unavailable and preserves the last measurements and predicted booking. Genuine silence and dead holders still expire. Independent Python canonicalization verified the new protocol digest `9dc0003d115f0f66fe43e9dc8a7f1ac15261aa00ed17708f24b62bc374cc9e12`.

The managed socket test reproduced refusal `20261216T124207874Z-1960-mkzex0`. All 12 managed watchdog and wire tests passed after the repair with 61 assertions `20261216T124225465Z-2486-qdaet2`. The host Rust wrapper passed all 27 tests `20261216T124255712Z-3371-oraw51`. The failed compile lane was retired. A corrected cut will use the normal producer with current verified unit-cache inputs.
