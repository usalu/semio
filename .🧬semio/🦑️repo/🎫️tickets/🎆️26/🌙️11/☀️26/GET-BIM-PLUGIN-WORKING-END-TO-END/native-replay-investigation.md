# Native replay investigation

The reviewed source receipt and plan hashes match the frozen snapshot `11ee309f406c`. Replay output `anw` was started through the repo tool registry as run `20261230T160755434Z-88724-v4z5k0`.

The TypeScript batch lock resolver validates each generated lock before retaining it in its overlay, but does not publish any stage until the entire batch succeeds and freshness is checked. Cancellation discards the stage. There is no supported durable per-workspace checkpoint interface. A sound implementation needs an authenticated identity for snapshot, staged closure, workspace inputs, base locks, toolchain, resolver configuration and registry state, validation on restore, final atomic freshness checks, schemas and equivalent Rust and TypeScript behavior. An online resolver makes lock validity alone insufficient proof that a resumed result corresponds to the same resolution inputs.

Host admission reported only 221 MB headroom, with native service requests waiting. The scheduler also recorded repeated MCP native preparation errors converting an error into `semio_os_mcp_port::channel_port::Fault`; the scheduler summary does not contain the source location.

The resumed replay found 254 of 306 Cargo workspaces affected and reached workspace 1 (`✏️s`). Its governed Cargo child, run `20261230T161154543Z-98720-6uzewg`, waited for a 512 MB tool-query capacity grant under swap pressure; the scheduler had no matching queued job to prioritize. `repo run-record show 20261230T160755434Z-88724-v4z5k0 --json` observes the parent run without interruption.

## Capacity recovery

The scheduler command can target a capacity-gate waiter by its exact request ID, session address or label, even when no scheduler job appears. The resolver child PID 98720 maps to request `d0ccb5dd51dca2a3d105de0e67f2a2a8`; priority does not bypass host admission. Its waiter remains behind earlier requests, while measured headroom remains negative. PID 81718 is the launchd-owned current host graph service with one client; it is not owned by this task and was not stopped. Other grant ownership is not established by matching historical PIDs, which may be reused.

After confirming the request ID still belonged to PID 98720, the coordinator authorized `repo scheduler prioritize d0ccb5dd51dca2a3d105de0e67f2a2a8 --priority=top`. The command confirmed top priority. Admission remained blocked by swap pressure and negative headroom; limits stayed enforced.

## Fleet and continuation

The host fleet summary attributes the interactive-service grants to `codex-8684bc`; the unadmitted process owner is unknown. The graph service is launchd-owned. The existing resolver and watcher remain separate running repo records. Run-record producers in both TypeScript and Rust write `finished` only for exit code zero; the watcher checks the pinned source receipt and stage before invoking the lock verifier. It therefore does not accept a normal failed run as finished.

Remote execution was reachable but its reported workers had no headroom and deny network, whereas this resolver is online and depends on a local frozen overlay. The only nominally free fleet host, g1-m12, reported deliberately paused replica sync, no registered remote executor, and disk free below its reported floor; its source cannot be assumed to match the frozen cut. No readiness control or remote process was changed. A local scheduled condition check could observe exact run and watcher receipts after chat ends, but it does not keep a machine or process alive. Cloud schedules cannot access this local frozen snapshot.

The host capacity report identifies PID 99431 as the fleet worker-status service and the interactive-service grant holders as MCP catalog processes. The warden reported `fseventsd` as the largest individual memory consumer and marked its restart refused. The exact resolver request retained top priority but remained blocked on memory. The `anw` source receipt existed while `anw/stage.json` did not; the resolver, its Cargo child and the watcher all remained running. Fleet blocker `g1-m15-680` records the lack of an attested, ready online worker.

## Cross-chat capacity check

The newer 4,944 MB Cargo waiters PID 59616 and 29605 are Energy test commands, not BIM release builds. The active Energy release thread records that its held `e4eedb829d55` compiler snapshot fails 15 current Energy landmarks; an earlier descriptor emitter is not a BIM component or a current candidate. No newer exact BIM lock or compiler success was found. The BIM child still holds the only top-priority request in the observed capacity queue. One sample had headroom −136 MB, pressure warn and active swap-out about 21.6 MB/s. The remaining large memory consumers and other chats' active work were left untouched; no admissible faster fallback was established.

The unrelated missing spherical-cavity source is present with two divergent implementations on peers. The g1-m21 importer and conic files match this machine exactly, while its required `cavities.ts` and `disk-difference.ts` are missing here; the g1-m16 version uses interfaces absent locally. The versions are active work and were not copied over each other.
