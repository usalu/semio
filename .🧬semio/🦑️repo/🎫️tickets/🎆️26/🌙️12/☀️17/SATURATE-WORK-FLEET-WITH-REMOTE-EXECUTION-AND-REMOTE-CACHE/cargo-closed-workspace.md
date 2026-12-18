# Cargo closed workspace: a Cargo command runs against exactly its closure

Follow-up of `cargo-member-settle.md` ("Not done" 1). Paths relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/` (M). L = `M/📚️library`, B = `L/🏗️build`, C = `B/🦀️cargo-closure`.

## 1. Verdict in one paragraph

`repo cargo` (and with it the broken sweep and compile health, which only call `repo cargo ... check`) and the install's native build now run Cargo against a generated closed workspace: exactly the path-dependency closure of the selected crates, the inheritable tables of the root manifest, and a lock derived from the root lock. In the real checkout (961 members, 2090 packages) a crate with 160 closure crates produced the same units as the whole workspace: 130 of 130 rustc units have the same `-C metadata`, the same `extra-filename`, the same arguments (target directories aside) and the same unit-cache key; and a second, real unit-cache chain build of the whole workspace after the closed build was 100 % `local-hit`. A missing or broken member outside the closure refuses the whole workspace (real cargo) and does not touch the closed one. Not wired, and why: section 6 (owner preparation and member discovery of `repo cargo`, the `runCmd("cargo")` relay, the native-build planning of the component passes, the snapshot lock settle). Those layers read every member before or beside the compile; the primitive they need exists and is tested, the layers need closure-scoped variants.

## 2. What Cargo really loads (four corrections to the first closure code)

The old `C/🟦️.ts` (`closureV1`, `closedWorkspaceV1`, `runClosedCargoV1`, never wired) was wrong on four points that real cargo showed:

1. **Dev dependencies of every member.** Cargo resolves the dev dependencies of all workspace members, and a path dependency inside the workspace directory is an automatic member. The closure Cargo loads therefore follows dev dependencies of every crate, not only of the roots. `manifestClosureV1` got `tests: "all"` (`L/⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts`); the need, the gate and the used-source selection use it, so settle, gate, cut and Cargo agree on one closure.
2. **Foreign workspaces.** A closure crate under the workspace directory whose own workspace root is another manifest (a plugin workspace) is not a member. Listed as one it would inherit `[workspace.package]` of the generated root (a real run gave `0.3.0` for a crate that has `9.9.9`). It is carried as a path dependency and listed in `[workspace] exclude`, as the root manifest does.
3. **Lock edges.** Pruning the root lock by reachability is not what Cargo writes for the smaller graph: an edge that only a member outside the closure asks for (a feature of a dependency) leaves the lock. `--locked` compares the text, so the reachable lock was refused on the real tree (`serde -> serde_derive`). The reachable lock is now the seed, Cargo settles it once (`cargo metadata --offline`, private directory), and `lockWithinV1` checks that Cargo only dropped: every package and every edge of the settled lock is in the seed, so no version moved and nothing was resolved anew. A root lock that is stale for the closure is therefore refused in the closed workspace exactly where the whole workspace refuses it (the invocation stays on the whole workspace and Cargo says so).
4. **Package ids are percent-encoded.** Cargo's JSON messages name a package `path+file:///…%F0%9F…`; a text replace of the generated root misses that spelling. `rebaserV1` rewrites three spellings (plain, backslash-escaped, `file://` percent-encoded) in streamed text and holds back only a possible prefix.

## 3. Design

```
args ──selectionOfV1──▶ subcommand, -p names, --manifest-path, whole-workspace flag, locked
      │ whole workspace / command that selects no crates / virtual manifest / unknown package ─▶ full (notice, reason en+de)
      ▼
roots (the package of the manifest + the -p packages, found by a member scan that tolerates broken members)
      ▼
manifestClosureV1(root, roots, {scope:"package", tests:"all", memo})    one closure for settle, gate, cut and Cargo
      ▼
closedWorkspaceV1: members = closure crates whose workspace root is the workspace, exclude = the others below it,
                   manifest = emit(cargo-features, [workspace] resolver/members/exclude, package, dependencies, lints, [profile.*])
                              checked by parsing it again (deep equality with the root tables),
                   lock = prunedLockV1(root lock, closure names)
      ▼
materializeClosedWorkspaceV1: <root>/.cache/w/<10 hex of digest>/   written once through a temporary directory
      - directory links (junction on Windows, copy for files there) for every entry of the checkout root and of every directory
        down to the workspace, except .git .cache .nx .venv node_modules and the generated Cargo.toml / Cargo.lock
      - Cargo settles the lock in the private directory, lockWithinV1 checks it
      - collected beyond 16 directories and one hour
      ▼
args: --manifest-path <generated>/<same relative path>, --locked added when neither --locked nor --frozen is given
cwd unchanged (.cargo/config.toml, rust-toolchain are found as before), environment unchanged
      ▼
output (stdout, stderr, JSON lines, provenance units) passes through rebaserV1(generated, root)
```

Why unit identities stay equal: Cargo hashes a path package into `-C metadata` relative to the workspace root, and the mirror keeps every crate at its relative path; the manifest keeps resolver, profiles, `workspace.package`, `workspace.dependencies`, `workspace.lints` and `cargo-features`; the lock keeps every pinned version. The unit cache never reads Cargo's identity (`cargoIdentityArguments` leaves `-C metadata` and `extra-filename` out of the key) and replaces the root of the working directory by a token (`portableKeyV1`), so the generated root does not enter the key either.

Fallbacks (`policy.texts.reasons`, en and de): `command`, `workspace`, `virtual` (silent, the intent of the caller), `manifest`, `package`, `closure`, `unsupported` (`[patch]`/`[replace]`), `root-package`, `path` (the generated manifest path exceeds 256 characters), `lock` (stale or unknown shape), `shape`. Everything else prints one bilingual notice line.

Lock-writing and whole-workspace commands (`update`, `add`, `metadata`, `install`, `--workspace`, `--exclude`) are not in `policy.commands` or select the whole workspace and run as before.

## 4. Files

Created (C = `B/🦀️cargo-closure`): `C/🧬️schema/🔣️.json` (policy, reasons, texts), `C/🔌️invocation/🟦️.ts` (`closeCargoInvocationV1`, `selectionOfV1`, `packageDirectoriesV1`, `rebaserV1`), `C/🧪️tests/🧫️fixtures/🔣️lock.json`, `C/🧪️tests/🧫️fixtures/🔣️selection.json`; ticket scripts `closed-live.ts`, `closed-live-missing.ts`.
Rewritten: `C/🟦️.ts` (`closedWorkspaceV1`, `prunedLockV1`, `lockWithinV1`, `workspaceDirectoryV1`, `materializeClosedWorkspaceV1`; the old `closureV1`, `pathDepsV1`, `runClosedCargoV1` are gone, no compat), `C/🧪️tests/🟦️.ts`, `C/🧪️tests/🐍️.py` (now the independent lock-pruning oracle).
Edited: `L/⚡️caching/🦀️cargo/🧮️manifest-closure/{🟦️.ts,🧪️tests/🟦️.ts}` (`tests: "all"`), `L/⚡️caching/🦀️cargo/🎯️need/🟦️.ts`, `L/⚡️caching/🦀️cargo/🚧️manifest-gate/🟦️.ts`, `B/📸️snapshot/🧊️frozen/📋️used/🟦️.ts` (all three: `tests: "all"`), `B/📸️snapshot/🧊️frozen/📋️used/🧪️tests/{🐍️.py,🟦️.ts}` (oracle and expectation follow the corrected closure: `ext/d`, the dev dependency of `b`, is part of it), `L/🗂️workspaces/🦀️cargo/🏃️command/{🟦️.ts,🧪️tests/🟦️.ts}` (`repo cargo`), `M/💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/{🟦️.ts,🧪️tests/🟦️.test.ts}` (install native build).

## 5. Wiring and evidence

| Path | Wiring | Evidence |
|---|---|---|
| `repo cargo` (`runCargoCommandV1`) and so the broken sweep (`repo cargo ... check --message-format=json`) and compile health | closes after `selectedCargoArguments`; the lease and the provenance keep the original arguments, stdout, stderr, compiler messages and provenance units go through the rebaser; notice on stderr | `🏃️command/🧪️tests`: a workspace with a broken member and a missing member runs `check -p app` through the real owner and real cargo; the compiler messages carry checkout paths only (percent-encoded package ids of an emoji directory included), the receipts contain no generated path, the whole workspace refuses (5 pass) |
| install native build (`nativeFallbackBuildV1`) | closes the `cargo build --release --locked --bins --manifest-path` of the frozen checkout, environment of the fallback, generated root below the fallback directory | real unit cache chain: the closed build writes `miss` for every unit, the whole-workspace build afterwards gives `local-hit` for every unit (same keys under the real wrapper), a build after a broken and a missing member hits again, the whole workspace refuses (13 pass) |

Real-cargo oracle, `C/🧪️tests/🟦️.ts` (13 pass, 392 expectations):

| Test | Proves |
|---|---|
| lock cases JSON + Python `tomllib` oracle | pruned lock text, qualifier removal when one of two versions stays, source disambiguation |
| generated lock equals the lock Cargo writes for the closed manifest, 5 closures | exact lock |
| closed metadata equals whole metadata for the closure | names, versions, features, edges, ids; members and closure |
| broken + missing member | whole refuses naming it, closed passes, same digest |
| stale lock | the closed workspace is not entered, the whole one refuses |
| a feature that only a member outside the closure enables | Cargo drops the edge, the locked closed build accepts it |
| units | every unit of a crate: same `-C metadata`, same `extra-filename`, same normalized arguments, same rlib bytes, same unit-cache key (`localKeyV1`, `normalizeRustcArgumentsV1`, `keyEnvironmentV1`, `pathSensitiveV1`, `canonicalWorkspaceArgumentsV1` of the repo); all units fresh when the closed build runs in the target directory of the whole build |
| workspace below the root (`ext/foreign`) | chain mirror, keys equal; `leaf`, a crate outside that workspace root, has another `-C metadata` (Cargo hashes its absolute path) and the same key; a crate that embeds `env!("CARGO_MANIFEST_DIR")` is keyed on real paths in both runs |
| mirror shape, fallback reasons, selection cases JSON, rebaser at every cut point and per character | structure and refusals |

Live on the real checkout (`closed-live.ts`, nightly-2026-07-20, real `Cargo.toml`/`Cargo.lock`, plain rustc because the compiler partition is refused here):

| Crate (closure) | Whole | Closed |
|---|---|---|
| `semio-framework-runtime-language` (1 crate) | metadata 6.4 s, 2090 packages | plan 0.5 s, metadata 0.1 s, 12 packages, lock 107 lines against 34054, packages and unit graph equal |
| `semio-framework-pack-json-source` (160 crates, 1 member) | metadata 15.5 s, `check` 40 s | plan 1.2 s (closure, settle), metadata 0.5 s, 142 packages, lock 2078 lines; `--locked` accepted; packages equal; `--unit-graph` equal (136 units); `check` 49 s (parallel with the whole run on a loaded host); 130 of 130 rustc units (bin, lib, proc-macro): same `-C metadata`, `extra-filename`, arguments and unit-cache key |
| same crate, scratch root mirror of the real tree with `does/not/exist` added to the root members (`closed-live-missing.ts`, shared tree untouched) | cargo: `failed to load manifest for workspace member`, status 101 | closed: status 0, unit graph written |

Other suites after the change: manifest-closure 6, need 25, gate 23, module-cut 14, snapshot 50, used 5 of 7 (the two failures are the `vitest` closure tests that failed before, `pulls no test runner`), `tsc --strict` on all touched files: no new error (`repo typecheck` cannot run on this host, its graph service refuses with `Case-sensitive host filesystem required for a directory partition`).

## 6. Not done (and what each needs)

1. **Owner preparation and member discovery of `repo cargo`.** `cargoCommandPreparationV1` (`L/🗂️workspaces/🦀️cargo/🏃️command/🟦️.ts`) starts `synchronize` for a workspace with `metadata.semio.repository`: it reads the roster of every member (`cargoWorkspaceMembers`, inputs of the receipt), runs `cargo update --workspace` and `cargo fetch --locked` over the workspace manifest (`🛠️preparation/🟦️.ts`, `🔒️locked`). And `selectedCargoArguments` resolves `-p name` by reading every member manifest (`cargoManifestDocument` throws on an unparsable one). So in the real repo `repo cargo -p x` still stops on a broken member manifest before Cargo starts, and a stale preparation receipt (any member manifest changed anywhere) reruns the whole-workspace update. Needed: a closure-scoped roster and receipt, `fetch` through the closed arguments (`update --workspace` stays the lock authority), and name resolution through `packageDirectoriesV1` (written, tolerant of broken members).
2. **The `runCmd`/`runCmdStatus("cargo")` relay** (`L/🏃️process/🟦️.ts` `cargoStreamingStatusOwnedV1`, used by lint, `native-orchestration`, many scripts) and the **component passes of the play build** (`buildRepositoryCargoArtifacts` -> `withCargoArtifactPlanV1` -> `captureCargoCompilationPlanV1`). Both first run Cargo over the whole workspace to plan (`cargo metadata` of the whole resolved workspace, a lock currency step through `ensureCargoLockCurrentV1`) and then admit the source boundary of the graph against the checkout; closing only the final spawn would change nothing. Needed: a planning-port decorator that closes `build|check|...` and the `metadata` of the plan (the rebaser already makes the result checkout-relative, so the boundary admission sees checkout paths), the lock ensurer kept on the original arguments, and a check that the boundary admission accepts the symlinked mirror. Not attempted without a way to run those layers end to end here.
3. `settleSnapshotCargoLocksV1` (`cargo update` of snapshot locks), `rust-warnings` (`cargo metadata --no-deps` lists every member on purpose) and the direct spawns (`wasm-build`, `runOwnedCommand("cargo")` of `guest-framework-check` and others) stay whole-workspace. `metadata` is deliberately not closable: its answer is the member list.
4. **g1-server**: `repo cargo` was not run there. The installed `repo` runs the sealed implementation, which does not contain these changes before a promotion, and the compiler partition is refused. The harness evidence above uses real cargo against the real tree.

## 7. Risks and limits

- Units that embed `env!("CARGO_MANIFEST_DIR")` as a value are keyed on real paths by design; in a closed run that path is the generated one, so they share with another machine only on an equal generated path. The test shows the effect, a count for the repo was not taken.
- Cargo's own fingerprints (not the unit cache) differ for crates outside the workspace root directory (Cargo hashes their absolute path): switching between a whole and a closed run in one target directory rebuilds those once locally. Keys and remote hits are unaffected.
- The generated root lives below `<checkout>/.cache/w`; a path above 256 characters stays on the whole workspace (`path`). No fallback to another directory: the unit-cache snapshot frame is found by the path of the working directory, so a root outside the snapshot would key differently.
- `--locked` is added to closed runs without `--locked`/`--frozen`: a lock that needs an update is refused (it was silently rewritten before). Windows junctions and file copies are written but not run here (the real-cargo tests need symlinks and are skipped without them).
- Closure and settle cost (large orchestrators such as play, 1220 crates): the closure is memoized per root set in `<generated>/.closures`, the lock settle runs once per distinct closure and lock.
