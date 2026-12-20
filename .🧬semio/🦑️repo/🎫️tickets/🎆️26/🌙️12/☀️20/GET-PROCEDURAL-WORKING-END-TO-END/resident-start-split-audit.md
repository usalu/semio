# Resident start split audit

The recovered peer client root exports `status::start::try_run`, but the live `client/🩺️status/🦀️.rs` does not declare `start`. The peer status declares `#[path = "../🚀️start/🦀️.rs"] pub(super) mod start;` and also changes status-reply interfaces. Live status differs from baseline `49057d1cb8cd`; replacing it would overwrite concurrent work.

Correct-schema `fleet mesh call ... read` checks found the declared `client/🚀️start/🦀️.rs` missing on g1-m04 (run `20261220T101610612Z-25619-a9x326`) and g1-m16 (run `20261220T101617816Z-25764-og23wj`). No exact authored start source has been recovered from these peers.

Coordinate the resident owner to obtain the missing authored module and reconcile the changed status interfaces with the live implementation; verify the start and status paths together before compiling. Do not copy the peer status over the divergent live file or invent a no-op start implementation. No source was modified in this audit.

## Authored cohort found on g1-m03

SHA-256 verified peer receipts: `20261220T101655837Z-26593-1etp8e`, `20261220T101740397Z-27699-1ujz86`, `20261220T101822288Z-28649-48ivac`. Paths below are relative to `resident/`.

| File | Peer SHA-256 | Live relationship |
| --- | --- | --- |
| `🚪️client/🚀️start/🦀️.rs` | `3e67fda7d3ff84d41f2814b6e215195a7ee3a77f2dd29f31ff6a9b92cba04c91` | absent |
| `🚪️client/🩺️status/🦀️.rs` | `5d41cd5b33525180d3061f1f138b232c8aea77071d6a26ac7f41e3dab3d9f6a1` | live `0d2d3b570f61e1593f6b47ab990b80b1bc7047b2d6534016a1c91292133f45b2`; baseline differs only in the three crate-split imports |
| `🚪️client/🐚️unix/🦀️.rs` | `ab5672d461600820e7973d480454605de4785c32d6154f648afff72e64747323` | live equals baseline `1634031f830df02022715c1643ddbf80cadb9423c95ba19065ad91a518eb14f2` |
| `🚪️client/🪟️windows/🦀️.rs` | `4cd5942481cae38b62a2b66f2770fa9735abbe5535b855c18a2e8cbda9d37967` | live equals baseline `f1fc9ccc42b787c1a917c3cce0d241b82c682a4f7273454bb934ae3f3c083c81` |
| `🚪️client/🪟️windows/🔌️abi/🦀️.rs` | `a1f56d0a572976a791591a592e72ebcbcf9f56ff74cd051a400070401b179647` | live equals baseline `d4545943ac691d1fc0c7c2e578c0f8cfcc52bc7e41592a4c5495818f1ba85db0` |
| `🧪️tests/🚀️start/🦀️.rs` | `522e69326dbd6cab4eedfd9978cc7c10fa1c70b94504b5672156272de28c2ab7` | absent |
| `🚪️client/🦀️.rs` | `0c5897f05652b97fe4765ddafbdbbbe78d369ecbc7355bbe50e7b64598260442` | live equals peer |

Peer status versus live has exactly four diff hunks: module declaration; reply selection enum and frame-selection condition; extracting unchanged status wire; passing MatchingRequest to transport. Thus the current status behavior remains the selected MatchingRequest variant; merge those hunks with guarded current-byte re-read, preserving all other content. Baseline-to-live difference is only imports, so peer status already contains those exact newer imports. Re-read all files immediately before edits; use exclusive creation for absent authored start and tests; adopt platform and ABI bytes only if still baseline; otherwise merge around live changes. Peer start requires held connections, non-consuming interrupt state, and Windows PeekNamedPipe; the peer transport and ABI changes form one coherent unit.

Current Cargo package is `semio-framework-repo-cli-resident-client`, with existing serde_json and internal session, launcher, run-record, metrics, and workspace dependencies; no additional dependency is apparent for this cohort. Platform targets are Unix and Windows. Suggested focused check after all package and workspace manifests resolve: `SEMIO_REPO_SELF_REINSTALL=off repo tools exec cargo -- test -p semio-framework-repo-cli-resident-client` (and Windows target on a Windows runner). Not run here. JS `resident/⌨️command/🌐️host/🟨️.mjs` still owns full start including consent and spawning; peer Rust only fast-paths a confirmed warm host and returns None otherwise. No tracked Rust caller of `resident_client::run_start` was found.

## Binding verification

Nightly parser-only request `20261220T102739464Z-40393-kvzjc7` queued for 3584 MB behind Cargo and was cancelled; no parser verdict. Direct path binding check `20261220T102757258Z-40775-sfhqwm` found the six restored files match peer SHA and all explicit source and test includes exist except `warm-route.json` and `windows.rs` in `🧪️tests/🚀️start`. Both exact authored g1-m03 files were SHA-verified from receipt `20261220T102805947Z-40900-33woyi` and exclusively created in `20261220T102822743Z-41325-vsb0uc`; hashes are `71ef39f467f827ac64183489febd0ca804521fb7da6d4cdaf03ad7cf40508cc3` and `b4c7f4eb6dc835bff86a5db8d80fc843e7dd8a2440042e66f637215ba0d26faa`. No Rust compile or test was run.
