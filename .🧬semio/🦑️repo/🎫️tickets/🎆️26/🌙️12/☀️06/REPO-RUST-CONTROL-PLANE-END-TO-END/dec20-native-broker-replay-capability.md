# Native Cargo Broker Replay Capability

The native Cargo unit-cache chain now declares `SEMIO_UNIT_CACHE_BROKER_REPLAY=unsupported` through the existing launch feature and the unit-cache schema. Native broker admission already accepts only the compiler admission and owned growth operations. A successful native cache restore therefore produces its ordinary verified hit and skips replay IPC, avoiding a misleading no-reply event for every native hit. An omitted or unrecognized replay mode disables replay.

The TypeScript admission launcher continues to declare `on`. The client sends its existing `cached` frame once, only after the wrapper's verified restore. It distinguishes a recorded reply, an explicit negative verdict, and absence of a valid verdict. The two wrapper entry points publish the existing replay event for recorded, a schema-declared replay refusal for negative, and the existing unreachable event for no reply. No new journal row is emitted for a known unsupported native capability.

Cache identity, closure and output verification, hit completion, compiler miss scheduling, grants and native growth remain on their existing paths. No native IPC contract, telemetry sample, service deployment or policy state changed. The in-flight live CLI check did not validate this new source.

## Evidence

- The typed replay outcome fixture failed against the earlier Boolean in `20261220T161045006Z-21383-pup79d`.
- Repo-gated broker renewal passed 5 tests and 23 assertions in `20261220T161309430Z-23767-1yg0bc`. The neutral mode and reply cases use private sockets and an independent SQLite oracle. The replay operation remains single-attempt after a connection drop.
- Repo-gated wrapper and native-chain fixtures passed 4 tests and 35 assertions in `20261220T161309430Z-23768-ptf8oa`. The scratch compiler fixture wrote a cold artifact and restored the same cache entry and bytes through the real wrapper. Its test broker received zero frames under the native chain and exactly one `cached` frame under the positive TypeScript-capable control. The independent Python chain oracle agrees on the authored unsupported state. Its fixture now also reflects the existing forwarding of explicit remote-cache off.
- The existing TypeScript broker exact-local-input test passed 1 test and 12 assertions in `20261220T161237742Z-23153-8hctme`. It exercises the real TypeScript broker in isolation and still confirms compiler measurements only through its matching local input key.

No Rust compiler job or deployed broker call was started for these checks.
