# BIM Plugin Test and Build Target Inventory (2026-12-04)

Read-only audit. No source file or git state was changed.

Method: the `repo show projects` and `repo graph` reads are not sealed on this machine ("Unknown build project"), so targets come from the `📋️project.json` files, Cargo manifests and router scripts in the tree. Run status comes from the ticket markdown in this folder (`oracles.md`, `bim-*.md`, `e2e-readiness.md`, and the `repo` log lines quoted there).

Shorthand: `M` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `🌎️hub/🧩️compositions/🏙️bim`, `S` = `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim`, `F` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim`.

## 1. Repo project targets (`📋️project.json`)

| Project | Target | Command | Covers | Ticket evidence |
|---|---|---|---|---|
| `@semio-tech/bim-plugin` (`H/📦️packages/🦀️rust`) | `test` | `repo run @semio-tech/bim-plugin:test -- [quick\|long\|exhaustive]` | Depends on `semio-hub-bim-component:component`, then `requireBimGuest` and `cargo test -p semio-hub-bim -p semio-hub-bim-component` with `SEMIO_BIM_GUEST_COMPONENT`. Includes the committed-descriptor native smoke test. | NEVER RUN. Blocked on the guest wasm. Ticket: "NOT run: `@semio-tech/bim-plugin:test`". |
| `@semio-tech/bim-plugin` | `guest-instance-check` | `repo run @semio-tech/bim-plugin:guest-instance-check` | Chromium editor and viewer open against the BIM guest, through `@semio-tech/framework-os-dev:prepare-bim-react-prototype`. | NEVER RUN. Listed as "Blocked on the guest component". |
| `@semio-tech/stdio-bim-plugin` (`S/📦️packages/🦀️rust`) | `test` | `repo run @semio-tech/stdio-bim-plugin:test -- [quick\|long\|exhaustive]` | `cargo test -p semio-hub-stdio-bim`: the `registered_surfaces` and `ifc_round_trip` binaries. | LAST FAILED. Attempt 3 on 11-29 gave 5 of 6 pass, the failing one comparing against the committed descriptor. Latest `repo run` exited 101 with no diagnostic, and the compile was killed by the host memory warden. |
| `semio-hub-bim-component` (`H/🧩️component`) | `component` (build dependency, not a test) | `repo run semio-hub-bim-component:component` | Builds the BIM guest wasm that both `test` targets require. | PARTIAL. Run 6 was compiling (76 crates) when last recorded. Runs 2 to 5 failed or livelocked. The `guest-component8.log` run predates the `reentersBase` guard, so it is unconfirmed. |
| `@semio-tech/bim-model-rs` (`M/📦️packages/🦀️rust/package.json`) | none | none | Package.json only, `scripts: {}`, no `project.json`. No test target exists. | n/a |

## 2. Cargo test binaries (explicit `[[test]]` entries)

| Manifest | Binary | Command | Covers | Ticket evidence |
|---|---|---|---|---|
| `S/📦️packages/🦀️rust/Cargo.toml` | `registered_surfaces` | `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path S/📦️packages/🦀️rust/Cargo.toml --test registered_surfaces` | Assembled app registrations, roles, hosted kinds and activation events against the committed descriptor. | NEVER RUN in the wired route. Ticket: "no executable `registered_surfaces-*` harness found". |
| `S/📦️packages/🦀️rust/Cargo.toml` | `ifc_round_trip` | same, `--test ifc_round_trip` | IFC round-trip. | NEVER RUN in the wired route. Same as above. |
| `M/👁️viewer/📦️packages/🦀️rust/Cargo.toml` | `ifc4` | `repo cargo ... -- test --locked --manifest-path <viewer Cargo.toml> --features testkit --test ifc4` | IFC4 viewer test, `required-features = ["testkit"]`. | No ticket evidence of a run. |
| same | `ifc` | same, `--test ifc` | IFC viewer test, `testkit`. | No ticket evidence of a run. |
| same | `viewer` | `... --test viewer` (path `🧪️tests/🔬️unit/🦀️.rs`) | Viewer unit tests. | No ticket evidence of a run. |
| same | `ifc-energy` | `... --test ifc-energy` (path `🚪️io/📤️export/🏗️ifc/🔥️energy/🧪️tests/🔬️unit/🦀️.rs`) | Energy IFC export unit tests. | No ticket evidence of a run. |

## 3. Cargo crate test families (not `[[test]]` entries)

There are 263 unique BIM-related crates. Most are discovered by the repo, not by a `repo` project. The ticket runs them with `repo cargo ... -- test --locked --manifest-path <crate Cargo.toml> -p <crate>`.

| Family | Count | Covers | Ticket evidence |
|---|---|---|---|
| `semio-s-artifact-bim-model-mut-any-N` | 190 | One mutation test per crate. | No consolidated pass recorded. |
| `*-tests` crates (e.g. `gestures-tests`, `families-tests`, `coordinate-tests`, `incremental-tests`) | 13 | Scenario tests for the model. | Sporadic per-crate runs only. `gestures-tests` appears most often (10 mentions). |
| `semio-hub-bim`, `semio-hub-bim-component`, `semio-hub-stdio-bim`, `semio-hub-stdio-bim-component` | 4 | Hub and stdio composition crates. | Covered only through the two `project.json` targets above. |
| `semio-s-plugin-flow-bim` (`F/🦀️.rs`) and `-component` | 2 | Flow extension crates. | No ticket evidence. |

## 4. Non-Cargo test folders in hub, stdio and flow

| Location | Files | Covers | Ticket evidence |
|---|---|---|---|
| `H/🧪️tests/🔬️surface/🦀️.rs` | 1 | Surface tests. | Not wired as a `[[test]]` entry. Runs only inside `bim-plugin:test`, so NEVER RUN. |
| `H/🧪️tests/🛂️committed-descriptor/🦀️.rs` | 1 | Committed-descriptor check. | Not wired as a `[[test]]` entry. Same as above, so NEVER RUN. |
| `H/🧪️tests/🌐️guest/🟦️.ts` | 1 | Guest verification (`verifyBimGuest`), used by `guest-instance-check`. | NEVER RUN. |
| `F/🧪️tests/🔬️unit/🦀️.rs` and `F/🧪️tests/🔬️extension-guest-standalone/🦀️.rs` | 2 | Flow extension unit and standalone guest tests. | NOT WIRED. `F/Cargo.toml` has no `[[test]]` entry, and the files are not under the package's `tests/`. NEVER RUN. |

## 5. Gherkin suites (41 `.feature` files) and oracles

Suites run as a Python oracle (`🐍️.py`) against committed fixtures, using the standalone command `python <suite>/🐍️.py check <fixtures>` with the workspace interpreter. `repo test-file` has no Python route (`oracles.md`), so these have no `repo` command. The TypeScript oracles (`defineTestAdapter`) run only inside the conformance host against the Rust subject.

| Suite (under `M/🧪️tests/`) | Oracle | Last evidence |
|---|---|---|
| costs | py | NO PASS RECORDED. Not in the `oracles.md` PASS list. |
| export-bim-1-bcf | py | PASS (standalone, `oracles.md`) |
| export-bim-1-energy | py | PASS |
| export-bim-1-gbxml | py | PASS |
| export-bim-1-gltf | ts | PASS (`three` check agrees, per a previous agent) |
| export-bim-1-ifc | py | PASS, including 7 sub-oracles |
| export-bim-1-ifc-energy | py | FAILED, then fixed. Stale measure tables regenerated, check agrees. |
| export-bim-1-ifc4 | py | PASS |
| export-bim-1-sheets-pdf | py | PASS |
| export-bim-1-sheets-svg | py | PASS |
| export-bim-1-svg | py | PASS (house table regenerated) |
| export-bim-1-zoning | py | PASS |
| gestures-bim-1 | py | PASS (60 cases) |
| infer-bim-1-annotations | py | PASS |
| infer-bim-1-ceilings | py | PASS |
| infer-bim-1-components | py | PASS |
| infer-bim-1-energy | py | PASS (fixed in the ticket) |
| infer-bim-1-families | py | PASS |
| infer-bim-1-finishes | py | PASS |
| infer-bim-1-levels-and-wall-heights | py | PASS |
| infer-bim-1-opening-frames | py | PASS |
| infer-bim-1-phases | py | PASS |
| infer-bim-1-plan-and-diagnostics | py | PASS |
| infer-bim-1-psets | py | PASS |
| infer-bim-1-quantities | py | PASS |
| infer-bim-1-ramps | py | PASS |
| infer-bim-1-schedules | py | PASS |
| infer-bim-1-sheets | py | PASS |
| infer-bim-1-solids-rest | py | PASS (9 cases) |
| infer-bim-1-solids-three | ts | NEVER RUN. Needs the Rust subject, and `model-rust.md` does not exist. |
| infer-bim-1-spaces | py | PASS |
| infer-bim-1-stair-runs | py | PASS |
| infer-bim-1-views | py | PASS |
| infer-bim-1-wall-depth | py | PASS |
| infer-bim-1-wall-joins | py | PASS |
| infer-bim-1-wall-solids | py | PASS |
| infer-bim-1-zones | py | PASS |
| modify-bim-1 | py | PASS (36 cases) |
| mutate-model-1-any | py | PASS (1576 quintets). A Rust runner also exists in the folder. |
| solids-bim-1-wall-depth-three | ts | NEVER RUN. Same as `infer-bim-1-solids-three`. |

Note: `💰️costs/🧪️.feature` is a nested feature file under `costs`, not a separate suite.

## 6. Summary of gaps

- NEVER RUN: `@semio-tech/bim-plugin:test` (including committed-descriptor), `guest-instance-check`, the BIM guest wasm build `semio-hub-bim-component:component` (not yet confirmed), the hub `surface` and `committed-descriptor` tests, the flow extension tests (not wired), the stdio `registered_surfaces` and `ifc_round_trip` binaries (no harness found), `infer-bim-1-solids-three`, `solids-bim-1-wall-depth-three`, and `costs` (no recorded pass).
- LAST FAILED: `@semio-tech/stdio-bim-plugin:test` (exit 101, then memory-warden kill), and `export-bim-1-ifc-energy` (fixed afterwards).
- Not reproducible through `repo`: the Python oracles (32 entry points in `oracles.md`) run standalone only.
- The 190 `mut-any-N` crates and the 13 `*-tests` crates have no consolidated pass record in this ticket.
