# Sealed fallback holes: why the snapshots could not run the sidecar roles, and the fix

Date 2026-12-20. Scope: `sealCodeV1` and friends (`🤝️shared-worktree/🛡️resilience`), the Rust twin (`🩺️attest/🧬️code`, `🔁️replica/🏃️daemon/🛟️supervise`, `🔁️replica/🛟️supervisor`) and the choice of the snapshot (`🛰️sidecar/🚦️ready/🪂️sealed-fallback`, `🛰️sidecar/🟦️.ts`).

## Cause per file

| Worker | Missing file | Cause |
|---|---|---|
| g1-m06 | `🚦️ready/📦️dependency-capacity/🔣️.json` | `🚦️ready/🟦️.ts` imports its module with the compact form `import{...}from"./📦️dependency-capacity/🟦️.ts"` and that module imports the JSON statically. The seal only checked the static imports of the four replica entries (`sealEntriesV1`), never the sidecar, and its expression needed a space after `import`, so the compact form was invisible even there. `importClosureV1` silently skips an import whose file is absent, and the seal of an existing digest was only refreshed (companions were checked, nothing else), so a seal taken while the JSON was not yet replicated stayed in that state for good. The fallback probe imports the entry and the role module, but the file is read lazily by the role, so the probe passed. Inferred from the code and from the server, whose four snapshots hold the JSON; worker snapshots could not be read (read-only). |
| g1-m16 | `📥️inputs/💾️storage/🧪️fixture` | `💾️storage/🔧️custody/🟨️.mjs` pins its consumer files at load time with `new URL("../🧪️fixture/🧬️schema/🔣️.json", …)` and `lstat`s each one. A `new URL` literal is a run-time read, not an import, so no closure ever followed it and no snapshot (none of the four on the server) carried it. The lstat of the first missing component, the directory `🧪️fixture`, is the error that was logged. |
| g1-m13 | `🛰️sidecar/🟦️.ts` | The sidecar launcher lies outside the module (`🤝️shared-worktree`), so it is sealed only when some module source happens to import it: it was no seal entry and nothing checked it. At the choice time only `stat(entry)` was asked. Two ways to lose it afterwards are certain from the code: a stale same-digest seal was `rm -rf`ed and rebuilt in place (a window of seconds, minutes at load 80, in which the whole snapshot does not exist), and `keep=2` pruning removes a snapshot under a running role. Which of the two (or a hole at seal time) hit m13 is unverified. Both windows are closed or reduced below. |

## Who reads the fixture folder at runtime, and should it

Only `🔧️custody/🟨️.mjs` (`graphFixtureSchema`, the `GraphFixture` policy consts of `withGraphFixture`). It reads `🧪️fixture/🧬️schema/🔣️.json`, a product schema (`semio:graph:diagnostic-fixture:v1`) that lived in a folder named fixture. Product code should not need a test folder, so the schema moved to its owner: `💾️storage/🧬️schema/🕸️graph-fixture.json` (same `$id`, same bytes). Updated readers: custody (same array index), `🧪️tests/🔏️closure`, the two observation tests, `🔧️tools/🏗️bazel/🎬️scopes`, and the schema document index of the os product. `🧪️fixture/🧫️cases.json` stays (test data, no product reader).

## Fix

Schema first (`🛡️resilience/🧬️schema/🔣️.json`): `SealRolesPolicy` (launcher, module directories of each of the eight roles, the extensions of literal reads), `RoleClosureCase` and the fixture key `roleClosure`.

TypeScript:
- `🧱️attestation-support`: the static import expression now accepts `import{x}from"…"` and `export*from"…"` (still never `import type`). New `roleClosureV1(root, entries, extensions)`: phase 1 follows static imports and literal `new URL("./x.json", …)` reads of the extensions; a file they name that is absent, and an absent entry, is a hole (`{path,target,kind}`). Phase 2 also carries the files lazy and type-only imports reach when they exist; a hole behind a lazy import is no hole. Comments are not read, `🧪️tests` is not entered.
- `🛡️resilience`: `sealRolesV1`, `sealRoleEntriesV1`, `sealRoleClosureV1`, `snapshotRoleHolesV1`, `sealHoleReasonV1`. `sealCodeV1` seals the closure of every role next to the module, refuses a tree with a hole as `incomplete-tree:<file> imports|reads <missing>`, treats an existing same-digest seal that lacks a file of the closure as stale and replaces it by building the new one aside and swapping with two renames (no window without snapshot). A tree with no sidecar directory (a lone module) is sealed as before.
- `🪂️sealed-fallback`: `newestSealedSnapshotV1(root, live, {modules, role, refused})`: with `modules` (the sidecar passes the modules of the role) a snapshot qualifies only when the closure of the entry, the role modules and their run-time reads is whole inside `files/`; every other intact snapshot is reported as `{digest, file}`. The controller says it as the typed note `refused` (EN and DE, schema `FallbackPolicy.texts.refused`, names the file) and stays on the live retry (`note: "none"`). Snapshots sealed before this change lack the read companions and are cleanly refused the same way (no compatibility layer).
- `🛰️sidecar/🟦️.ts`: passes `modules`, `role` and the refusals. `SIDECAR_PROBED_MODULES_V1` stays as it was (the sidecar must not read the replica schema eagerly); a test pins it equal to the schema.
- `🔁️replica/🥾️entry/🟨️.mjs`: the same expression fix in `relativeImportsV1`.

Rust twin: `semio_framework_attest::code::{role_closure, missing_static_imports, static_specifiers, url_reads, without_comments, Hole}`; `supervisor::{seal_roles, SealRoles}`; `supervise::code_snapshot` refuses the holes (entries and roles) and seals the role closure; `supervisor::code::seal` replaces a same-digest seal that lacks a requested file and swaps by renames.

## Tests (language-agnostic)

- `🛡️resilience/🧪️tests/🧫️fixtures/🔣️.json` key `roleClosure` (9 trees: JSON import, minified import, missing read companion, lazy/type-only, entry hole, read code followed, comments and tests dir, hole behind a lazy import), played by TypeScript (`🧪️tests/🟦️.ts`), the independent Python oracle (`🧪️tests/🐍️.py`, its own scanner) and Rust (`🩺️attest/🧪️tests/🦀️.rs`).
- Seal of a synthetic tree with a role entry that has a JSON import and a runtime companion; seal of a tree with a hole (JSON, read, entry), healing once the file is there; replacement of an old same-digest seal; the real worktree closure carries the graph schema and no fixture folder.
- `🪂️sealed-fallback/🧪️vectors.json` text vector `refused` (Python oracle updated), a hole snapshot is skipped and a whole one chosen, the controller refuses with the named file in EN and DE, and the probed modules equal the schema.
- Rust `supervise`: a tree whose role lacks a JSON or a read companion is refused, a whole one seals both.

Commands:
```
cd /Users/ueli/Documents/semio
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
M=./🧰️framework/🛍️products/🦑️repo/🔨️modules
timeout -s KILL 1200 $BUN test --timeout 120000 $M/🤝️shared-worktree/🛡️resilience/🧪️tests/🟦️.ts
timeout -s KILL 1200 $BUN test --timeout 120000 $M/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🪂️sealed-fallback/🧪️tests/🟦️.ts
timeout -s KILL 1200 $BUN test --timeout 120000 $M/🤝️shared-worktree/🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts
timeout -s KILL 1200 $BUN test --timeout 120000 $M/📚️library/🏗️build/📥️inputs/💾️storage/🧪️tests/🔏️closure/🟦️.ts
# from 🩺️attest/📦️packages/🦀️rust and 🔁️replica/🏃️daemon/📦️packages/🦀️rust
RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check cargo test --offline -- role_closure static_import
RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check cargo test --offline -- a_tree_whose_sidecar_roles snapshot_of_the_store
```

## Reconciliation with the round 11 fallback (blocker session)

Its choice of snapshot (intact, entry present, not skipped, clean import probe, at most `snapshotCandidates` probes, refusal of a snapshot that fails at start, fallback for every role) and its tests are kept as they are. Mine only adds, before the probe, the closure check (`modules`, `refused`, `refusals`, text `refused`). Both test sets run together in `🪂️sealed-fallback/🧪️tests/🟦️.ts` (12 pass). Making `import{x}from"…"` visible to the static closure exposed 41 eager cross-module reads that the round 11 law (`🧪️tests/🔒️role-closures`) had never seen; they are added to its census ratchet (30 to 71 rows), the law passes (2 pass).

## Status of the checks

TypeScript: resilience 39 pass, sealed-fallback 12 pass, role-closures 2 pass, boot-schema-reads 3 pass. Rust attest twin: 2 new tests pass. Rust supervisor and daemon crates (`code::seal` swap, `code_snapshot`, the supervise test) could not be compiled: `semio-framework-value` fails on another session's half edit (`shared_typed_root_projection`); the edits are unverified by a compiler. `💾️storage/🧪️tests/🔏️closure` fails at its owner row (`groupPaths` empty) after the fixture move; its fixture-index assertion passes; I could not show that the failure predates my change.

## Observed while testing (not mine)

The role closure of the live tree has a real hole right now: `🌡️host-capacity/🧹️disk-watermark/🟦️.ts` (modified, not committed) imports `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🔣️.json`, which HEAD deleted. A seal of this tree is refused until it is fixed, which is the point of the change.

## Files

See the final message of the task; the list is the union of the paths named above.
