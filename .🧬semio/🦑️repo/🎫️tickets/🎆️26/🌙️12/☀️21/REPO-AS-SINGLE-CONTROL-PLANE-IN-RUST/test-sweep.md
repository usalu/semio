# 🧹️ TypeScript test sweep (interim, paused)

Run in a private copy inside a sandbox without network, one file per program unless batched. Verdicts are from the copy as cloned on 23 Dec; files patched since need a rerun.

- Judged: 1494 files (green 1207, red 287). Group A left: 1169. Groups B and C: not started.
- Also judged by the coordinator and skipped here: 619 first-look files and 66 door tests (`🗑️generated/first-look-tests`, `🗑️generated/door-tests`).

## ❌️ Product faults named (owner)

| Fault | Owner |
| --- | --- |
| `FundingPublishedBacking` schema forbids `format`; `settleAbsentNativeStorageChildV1` releases the charge without rechecking; the journal no longer reports append progress; the platform facade imports `🧹️cleanup/🎛️command/🪫️unmounted`; 15 raw `statfsSync` sites bypass the free-space port | native storage |
| The host-capacity TypeScript learner lacks the cancelled-unit rule | host capacity |
| Paths longer than 256 characters | open (path law) |
| `processExistsV1`/`processZombieV1`, `directSnapshotPinEnvironmentV1`, `HOST_SEAL_ENVIRONMENT_V1`, `bootPhaseLabelV1`, `withoutHostRequesterV1` are promised by tests and missing | resident promises |
| Native scheduler `serves()` accepts only `SEMIO_REPO_SEAL=live`, which the compiled schema no longer allows: scheduler writes are never answered natively; its fixture `🚪️native/🔣️.json` asserts that | scheduler (Rust) |
| Rust `rust-change` command still accepts `SEMIO_REPO_SEAL=live` | Rust |

## 🔁️ Run after the next build

Suite `build-source-closure` (`🏗️build/🗂️suites/🔣️.json`): builds project `@semio-tech/repo-cli-rs`, target `build-cli`, binary `repo`, passes `SEMIO_TEST_SNAPSHOT_WORKER`, needs `SEMIO_TEST_ARTIFACT_DIR`. Covers `🏗️build/📸️snapshot`: `🧮️digest`, `📋️inventory`, `📜️manifest`, `🧊️frozen/🗂️selection`, `📈️progress`.

## 🧰️ Need their suite runner

`🧪️testing/🦀️cargo/🎯️exact/🍎️image`, `🏃️execution/🧾️inventory`, `📤️arguments/🧳️two-checkouts`, and the one behind 77333ed5.

## 🖥️ Need the machine

- `🏗️build/🪂️runs/🧪️tests` “the public build door detaches…”: the door needs a sealed snapshot, which a private copy does not have.
- `🏡️resident/🧪️tests/🏗️provision` “the registered pinned watcher answers…”: needs the mounted output root.

## 🌐️ Tests that would reach the network

- `⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🍞️bun/🧪️tests` fetches registry.npmjs.org.
- `⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🦀️crates/🧪️tests` fetches index.crates.io.
- `🤝️shared-worktree/🗺️topology/🧭️addresses/🧪️tests` uses the broadcast address; the mesh case "an unreachable peer with a stale attestation is woken" sends real packets outside a sandbox.
