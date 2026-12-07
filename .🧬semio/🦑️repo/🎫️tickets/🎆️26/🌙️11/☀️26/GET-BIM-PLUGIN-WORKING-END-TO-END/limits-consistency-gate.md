# Limits consistency gate

`repo limits <paths>` (and the `limits` step of `repo land`) refuses early, without cargo, what half-landed edits break in native builds.

## What is checked

| # | Failure | Finding | Where |
|---|---------|---------|-------|
| 1 | `#[path = "..."] mod x;` whose file moved or never landed | `module.path-missing` (new kind `module`) | new `limits/🧭️module-paths` (TS + Rust) |
| 2 | duplicate `[workspace] members` entry (normalized: `a` and `./a`) | `lock.member-duplicate` | `limits/🔒️lock` |
| 3 | workspace member or path dependency (own or inherited) missing from the owning `Cargo.lock`; path dependency whose directory has no manifest | `lock.member`, `lock.dependency`, `lock.version`, new `lock.path` | `limits/🔒️lock` (path-dependency closure) |
| 4 | `{ workspace = true }` without `[workspace.dependencies]` entry | `lock.workspace-dependency` (already existed; now also reached through path-dependency closure and reported against the right workspace manifest) | `limits/🔒️lock` |
| 5 | `use crate_x::module::symbol` of a symbol that does not exist | not done: needs the compiler; no cheap metadata route exists | |

## Scope

* Module mounts: every written `.rs` file plus every `.rs` file of the crate that owns a written or removed Rust file (nearest ancestor folder with a `[package]` manifest, also `📦️packages/🦀️rust`; a package at the checkout root is not swept; cap `consistency.maximumFiles` = 20000). A moved file breaks mounts in files nobody wrote, hence the crate sweep. `repo land` passes removed `.rs` paths too (`removed` port), and now also runs the step for a delete-only changeset.
* Mounts are resolved as rustc does: beside the source for a plain mount; below the inline modules, with and without the module folder of a non-`mod.rs` source, for a mount inside inline modules (candidate set, so no false positive on either layout). Absolute, Windows and checkout-escaping paths are not judged. Comments, strings, raw strings and macro bodies are no mounts.
* Cargo: manifests of the given paths, their workspace members, the holder of the workspace, and now the path-dependency closure (checked once per workspace + manifest).

## Landing

`repo land` limits gate: `limitsRefusalsV1` fails the gate for every `module` finding and for lock findings of codes `missing, member, version, manifest, workspace-dependency, member-duplicate, path` (policy `consistency.refusedKinds` / `refusedLockCodes` in `🚧️limits/🔣️.json`). `dependency`, `stale`, `requirement` stay warnings (they depend on exact semver resolution).

## Schema-first texts (en + de)

`🚧️limits/📖️texts/🔣️.json`: `module.path-missing`, `lock.member-duplicate`, `lock.path`. Schema enum `kind` gained `module`. Catalog summary and notes of `limits` (en + de) and the help fixture were updated.

## Tests and oracle

* `🚧️limits/🧪️tests/🧭️module-paths/🟦️.ts` + `🐍️.py` + `🧫️fixtures/🔣️.json`: 10 mount worlds and 9 workspace worlds. Python 3.9 oracle (own mini TOML reader, own mount/candidate/owner logic, reuses only the lexer of the existing `🐍️rust.py`) must give the same findings as TypeScript and as the declared expectation. Third party: `rustc` (if a toolchain resolves in the checkout) must report exactly the missing files this check names (`couldn't find file`).
* Rust native: `mounts`/`candidates` compiled standalone with `rustc` (stubbed JSON and inventory, real tokenizer and paths crates) and compared line by line with the Python oracle on all fixture sources: identical. The lock module compiles standalone against the real toml-syntax crate. No cargo was run; the native binary has not been rebuilt, so the existing native parity test (`SEMIO_NATIVE_LIMITS_CLI`) was not run. Until the binary is rebuilt, the policy JSON mismatch makes native `repo limits` fall back to the TS runtime by design.

## Files

Created: `🚧️limits/🧭️module-paths/🟦️.ts`, `🚧️limits/🧭️module-paths/🦀️.rs`, `🚧️limits/🧪️tests/🧭️module-paths/{🟦️.ts,🐍️.py,🧫️fixtures/🔣️.json}`.
Changed: `🚧️limits/{🔣️.json,🟦️.ts}`, `🚧️limits/🔒️lock/{🟦️.ts,🦀️.rs}`, `🚧️limits/⌨️command/🦀️.rs`, `🚧️limits/⌨️command/📋️report/🦀️.rs`, `🚧️limits/🧬️schema/🔣️.json`, `🚧️limits/📖️texts/🔣️.json`, `🚉️land/🔬️gates/🟦️.ts`, `⚙️operations/🔣️catalog.json`, `⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json`.
