# repo-cli crate split (2026-12-09)

## Limit
`semio-framework-repo-cli` failed source admission with 18512 active lines against 18500. The limit is the policy default `maxActiveLines`/`maxSourceBytes` of the native-build source admission (`🏗️native-build/📥️source/🎟️admission/🟦️.ts`, text `source.active-lines-exceeded`). It counts the whole closure of `#[path]` modules, not only files below the crate folder. A per-crate `rust-source-boundary` can only lower it (`Math.min`). The limit was not raised.

## What moved
The host-capacity command family (`capacity_observation`: status, scheduled run, workers, tool admission, checkout contract, disk admission, sealed status) left repo-cli as three crates. Source files stayed in place; only the including crate changed.

| Crate | Root | Files / lines (my count) |
| --- | --- | --- |
| `semio-framework-repo-capacity-command` | `📚️library/🏗️build/🌡️host-capacity/⌨️command/📦️packages/🦀️rust` | 12 / 1832 |
| `semio-framework-repo-sealed-status` | `📚️library/🏗️build/🏛️sealed/📊️status/📦️packages/🦀️rust` | 4 / 538 |
| `semio-framework-repo-disk-admission` (extracted by another agent from the same closure) | `📚️library/🏗️build/🌡️host-capacity/💽️disk/📦️packages/🦀️rust` | 3 / 625 |

repo-cli closure: 18014 -> 15333 lines by the same count (admission counter before: 18512; expected about 15.8k now).

Why three: the capacity crate alone measured 289930 of 262144 bytes (embedded schemas). The sealed status moved out (it owns the template filler `fill`, which capacity status imports); disk admission was split by another agent.

## Interface (no shims)
- repo-cli aliases the crate as `capacity_observation` (`pub use semio_framework_repo_capacity_command as capacity_observation;`), the same idiom as `lease_status` and `scheduler`.
- `Runtime` trait + `Invocation` struct in the capacity crate replace the former reach into `script_runtime` and `entrypoint::RuntimeArguments`. `script_runtime::CapacityRuntime` implements it; `try_capacity_run` and `try_worker` take it; the binary entrypoint passes `&CapacityRuntime`.
- Wiring: root `Cargo.toml` members, `Cargo.lock`, `📋️build-owners.json`, repo-cli `Cargo.toml`.

## Other fixes made on the way (not mine)
- `unit-hashes/🥀️retire`: loop variable `digest` shadowed fn `digest()`; renamed (later superseded by the other agent's split).
- `Cargo.lock`: `semio-framework-replica-operations` lacked its `serde_json` entry.
- Headroom-lease extraction requested by the coordinator was not done: unit-hashes was already about 181 KB after another agent moved headroom, kick, relief and policy into crates; `🎟️lease` is coupled to ledger, measure, host and root `Options`.

## Verification
- `repo cargo check -p semio-framework-repo-capacity-command --lib` and `-p semio-framework-repo-cli --lib --bins`: pass (before disk/sealed split); disk-admission, sealed-status and capacity-command compiled inside the later full install build (repo-cli reached link).
- `SEMIO_HOST_CAPACITY=off repo run repo-mcp:install`: builds, then fails at the final step: "Native installation refuses an executable owned by another installer". Cause (`💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs` `owned_entry`): `~/.local/bin/repo` (63 MB, Dec 8 22:40) is neither a launcher seed nor equal to the new frontend digest. The installed binary is unchanged; restoring the seed (bootstrap setup) is an owner decision, not done.
- Consequence: `repo test-rust` (headroom-lease test) answers "Cargo runs only through the native repo binary"; `repo cargo test -p <3 crates> --lib` waited on other agents' installs and timed out. **The capacity, sealed-status and headroom-lease tests were not run.**
- Promote: `SEMIO_REPO_SEAL=promote repo fleet status` succeeded (sealed snapshot 6802c2e1fb0c, fresh).
