# Native Serve Status and List

The Rust reader folds local supervisor events into the existing serve record and reads the heartbeat, supervisor liveness, and log size. It uses the authored event and language contracts. The reader skips torn JSON lines and bounds the journal snapshot. It keeps the first ready address and first failure and preserves terminal phases. It uses the existing cross-platform process liveness port.

The catalogue routes supported `serve status` and `serve list` queries through this code. The native reader reports a failed named launch with exit 1 and lists all readable launches in the same order as the TypeScript command. An unknown launch and other serve verbs reach the existing implementation. The query opens neither a supervisor nor a process-tree handle with termination rights.

The existing 13 neutral journal scenarios passed with the pinned Rust compiler and the independent Python oracle. The physical journal fixture passed against Rust and the TypeScript reader. Ajv validated the TypeScript record. The isolated production command passed nine invocations covering list and status, named ready and failed phases, English and German notices, language prefix, and the unhandled routes. The authored and compact operation catalogues agree on the native handler. A public executable smoke remains pending a release that includes the updated catalogue.

Runs: Rust journal and physical fixture `20261216T034530173Z-48836-r1m4xu`, Python journal oracle `20261216T034154483Z-42200-o4acp0`, TypeScript physical reader and Ajv `20261216T034552663Z-49905-14s5cc`, native command `20261216T035135519Z-58791-v6vl25`, and runtime catalogue parity `20261216T035135504Z-58792-3puiku`.
