# 🏝️ Rust sources of repo outside the workspace

State 23 Dec 2026, noon, live. Found by following `mod`, `#[path]`, `include!` and every quoted `.rs` path from the 1,024 workspace members and from the manifests; read by script, nothing was compiled. 2,235 Rust files belong to repo, 2,036 of them are reached from a member. The rest:

## Programs handed to `rustc` directly

| Source | Built by | Round 18 |
| --- | --- | --- |
| `📚️library/🏗️build/🚦️rustc-gate/🦀️.rs` and its tests | `🚀️ensure/🟦️.ts`; the tests by hand | compiled, tests run |
| `🚀️launcher/📥️install/🦀️.rs` with `🤝️handoff/` | `📥️install/🟨️.mjs`, and tests | compiled |
| `📚️library/🏗️build/🏡️resident/🔭️watch/🦀️rust/🦀️.rs` | `ensureWatcherV1` in `📚️library/🏗️build/🏡️resident/🔭️watch/🏗️provision/🟨️.mjs` | compiled |
| `📚️library/🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs` | `🪟️job-object/🟦️.ts` | no: made for Windows |
| `📚️library/🔮️oracles/` `↪️rust-divergence-callback`, `🧲️rust-physical-reference-context` | their TypeScript tests | no |

## Manifests with a workspace of their own

`🎛️dashboard/🤖️journey-driver` (6 files) and its `🧭️journeys`; `📚️library/🧹️normalization/🔮️oracles/📦️package-boundary-classification`. Round 18 does not build them.

## Test cases for the test host

The files `🧪️tests/<case>/🦀️.rs` beside a `🥒️.feature` use `semio_repo_test_host`; the test host builds them, not the workspace. They are most of the remaining files. Many of them stand in `🧭️test-registration/🧪️tests/orphans.json`, the existing list of tests without a run (it expires on 28 Feb 2027).

## Sources for which I found no crate and no build call

Probably left behind by earlier moves; each needs a look by its owner before it is deleted.

- `📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/`: `📈️grow`, `📏️cap`, `📏️need`, `📜️journal`, `🕸️retirement`, `🗑️orphans`, `🧷️rebind`, with tests; the parent module now takes in only `identity`. Also `🔎️probes/💿️disk-arbitration`.
- `📚️library/🏗️build/🏡️resident/🚪️client/`: `📨️frames`, `🔑️key`, `🚀️start`, `🪪️identity`
- `📚️library/🏗️build/🗓️scheduler/⌨️command/`: `status_contract.rs`, `status_route.rs`; `🪂️runs/⌨️command/receipt.rs`
- `📚️library/🏗️build/🚢️fleet-status/`: `⌨️command/🚦️routing`, `🕸️mesh/📥️reach`, `🩺️why-not-ready/📦️roster`
- `📚️library/🏃️process/🦀️cargo/🛤️native/`: `🗑️unit-hashes/🌱️incremental`, `🗑️unit-hashes/🏜️idle-targets`, `🚰️gc-once/🖼️images`
- `🤝️shared-worktree/🔁️replica/⚙️engine/`: `📚️history`, `🚧️faults`, `🧪️tests/history-scan.rs`
- `🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🛰️ensure/📦️packages/🦀️rust/🦀️.rs`: the package is a dependency of the command line, only this one file is not named

An error in these files is seen by no build.
