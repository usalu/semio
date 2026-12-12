# Lane TS4: test-entry boundary splits, clusters C8 + C9 (12/12)

## Done (measured with limitsMeasureCrateV1, all kinds; all <= 90 % of each limit)
| crate | before | after (files/bytes/lines) | what moved |
|---|---|---|---|
| semio-plugin-declared-capture-tests | 19f/157771B/1019L (limit 16/131072/1024) | 11/84369/640 | typed-command, reserved checkpoint/child-vcs, emission-capture test mods moved to new crate semio-plugin-declared-capture-command-tests (12/102726/578); registered in Cargo.toml members + build-owners + Cargo.lock |
| semio-os-run | 4072L | 11/181017/2867 | unit tests became `[[test]] unit` integration entry (`🧪️tests/🔬️unit/🧪️.rs`) |
| semio-os-inference | 3086L (limit 3000) | 13/142306/2089 | unit tests -> `[[test]] unit` |
| semio-framework-repo-test-runner | 4199L | 13/152569/3496 | unit tests -> `[[test]] unit` |
| semio-framework-repo-cargo-unit-hashes | 298150B/4307L | 13/185160/2647 | unit tests -> `[[test]] unit` |
| semio-os-kernel | 263461B (peak test entry) | 14/179506/2354 | sqlite_snapshot_native_admission entry split: new `sqlite_snapshot_native_encoding` entry (encoding, retirement, allocation); shared helper in `snapshot-capability/🧪️tests/🧰️native-support` |

## Verified
- Measurements only (bun m.ts). Compile of all of the above NOT yet run: the shared cargo queue held `repo cargo test -p declared-capture(-command)-tests` for 40+ min (pid 81147). Integration entries use `use super::*`-style tests against the pub API; private-item use may surface as compile errors.

## Not done (need lib seam splits: tests use crate-private items / cfg(test) internals)
guest-contract, reactor-lifecycle, interpreter-runtime, decl-views, mcp-plugin-runtime, host-guest-runtime, sync-native, native-identity-tests (tests alone do not reach 90 %), replica-engine (waits for IN8; its 1315-line test file is the candidate for the same `[[test]]` move).
