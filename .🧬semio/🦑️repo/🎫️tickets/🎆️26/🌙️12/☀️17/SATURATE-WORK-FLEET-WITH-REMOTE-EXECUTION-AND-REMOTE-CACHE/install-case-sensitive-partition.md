# Install and the Case-Sensitive Compiler Partition (g1-server, 2026-12-17/18)

## Root cause

`Case-sensitive host filesystem required for a directory partition` (reference 21d6df69, latest in `~/.local/share/semio/repo/reinstall.log`, run `20261217T203310032Z-87765-eo6cs3`, also `...T140327696Z-53042-i2d7r1`) is the `caseInsensitive` refusal of the directory backend, thrown by
`withRepositoryCompilerStoreOwnedV1` (`.../enforcement/🏗️compiler/🟦️.ts`, lines 75 and 79) when the compiler opens the `rust` partition and the partition is not a case-sensitive mounted image.

Why that partition is a directory partition, and not the mounted image the selection would choose:

1. Backend selection is already correct for a fresh partition. `selectNativeStorageBackendV1({platform:"darwin"})` prefers `mounted-image` (`kernel-quota`), which creates `Case-sensitive APFS`.
2. An existing partition keeps the backend that owns its anchor (`selectAnchoredNativeStorageBackendV1`, retained owner). g1-server still has `.cache/b/r` born at 04:11 on 2026-12-17 as `directory-partition` with `caseFold: insensitive` in `fixed.dir` (103079215104 bytes declared, 19 GiB used). Its owner stays `directory-partition` forever; a directory cannot become case sensitive on macOS (only an APFSX volume can).
3. The replacement (funded mounted lane under `.cache/compiler/darwin/parent`, placement `repositoryFundedDarwinCompilerPlacementV1`, adopted by the compiler through `withAdoptedDarwinCompilerChildV1`) landed in the tree but was never born on this host: `.cache/compiler/darwin` is an empty private fence directory (20:01), no `fixed.dmg` for it in `hdiutil info`. The only production callers of its birth, `provisionDarwinCompilerSubstrateV1`, are `repo tools setup all` (runtime `🟦️.ts`) and the MCP staging path, both gated by the setup authority; `repo run repo-mcp:install` is not a birth caller, so it can only adopt a lane, never create one.
4. Nothing retired the old fold-safe `.cache/b/r` once the lane existed (gap 2 of `darwin-compiler-substrate.md`), so after a lane birth the 19 GiB (103 GB declared) cache would linger on a 95 % full volume (51 GiB free) and the `rust` budget partition would keep its reservation.

State after the other lane's work (not mine): `install` no longer fails with 21d6df69. `compilerPartitionUsableV1` (release `🟦️.ts`) detects "no funded lane and host refuses case" before admission and builds the release with the declared native cargo fallback (`🛟️native-fallback`). That fallback is a workaround, not the substrate: run `20261217T213632004Z-46248-io8us7` compiled the whole workspace natively (28 min 18 s), then failed after `Finished` with `Internal error: The "path" property must be of type string, got object (reference 86e4f0b3)` (in the fallback stage/publish step after `nativeFallbackBuildV1`; not analysed further, owner is the fallback lane).

## Fix (this ticket)

New owner `🍎️substrate/🌱️birth/♻️retire/🟦️.ts` (under the compiler substrate):
- `observeOriginalCompilerCaseV1(directory)`: case mode of the original `rust` partition from its published anchor alone (`fold-safe` | `sensitive` | `absent`; ENOENT is `absent`, an unreadable anchor is refused, never taken for absent). A mounted image keeps no directory anchor, so only a case-folding directory partition is ever a retirement candidate.
- `selectOriginalCompilerRetirementV1(original, lane)`: pure decision, `retire` only if the original is `fold-safe` and a case-sensitive lane already exists, so the host is never left without a usable compiler.
- `retireFoldSafeOriginalCompilerV1(workspace, invocation, control)`: retires through the existing whole-cache reset owner (`resetInactiveRepositoryCacheNamespaceV1(..., "rust")`, the same code as `repo run repo-cache-reset:cache-reset-rust`: authenticated, exclusive maintenance, quarantine, recomputable retirement; busy or uncertain ownership is kept and reported `false`). No migration script, no new deletion code.

Wiring (`🏗️build/⌨️command/⚙️runtime/🟦️.ts`, `repo tools setup all` on darwin): substrate provisioning now runs first, then the retirement, then the dependency store preparation. Reason for the order: the birth is small and independent, while the dependency store preparation was observed to run 30 to 60 minutes and, in run `20261217T221542797Z-41154-3sdal1`, to stop after 1800 s without progress ("preparing the stores ... 1367760 steps"); a stalled store must not keep the compiler lane unborn. The retirement is idempotent: any later `tools setup all` retires a leftover fold-safe `rust` partition once the lane is present. A failed retirement (see verification) keeps the partition, prints a bilingual notice and does not fail the setup; a cancellation still propagates.

Selection: no change to `🔌️backends/📋️contract` was needed; `withNativeStorageSelectionAtV1` (scoped to the retiring capsule) is untouched and `🏃️process/🔒️leases/` was not touched. The behaviour "case-insensitive host: mounted image" is the lane birth; the test below pins the selection law that makes retirement necessary (a published directory anchor keeps its owner, a retired or absent one selects `mounted-image`).

## Tests (language-agnostic json cases plus third-party oracle)

`🌱️birth/♻️retire/🧪️tests/🔣️.json` (`decisions`, `anchors`, `selection`) and `🟦️.test.ts` (6 tests, 38 expectations, pass):
- decision table (6 rows) is replayed against SQLite (`bun:sqlite`) as the independent oracle;
- real anchor files written with `nativeDirectoryAnchorBytesV1`, mode compared against SQLite `json_extract` of the same JSON text (fold-safe, sensitive, absent);
- unreadable anchor throws;
- a failed retirement is reported on stderr and returns `false`, a cancelled one rethrows;
- retirement calls the reset only for `retire` (0 or 1 resets) and returns `false` when the reset declines a busy partition;
- selection rows (`retired-host-is-reborn-mounted`, `unretired-fold-safe-directory-keeps-its-owner`, `mounted-lane-keeps-its-owner`).
Run: `bun test .../🌱️birth/♻️retire/🧪️tests/🟦️.test.ts` (about 60 s on the loaded host, import cost). Syntax of the edited runtime file checked with `bun build --no-bundle`. `repo typecheck` was not run (host load 33 to 45).

## Verification on g1-server

Facts measured live with the real modules (probe script): original `.cache/b/r` observes `fold-safe`; funded placement resolves (parent `.cache/compiler/darwin/parent` 16 GiB, child 11.5 GiB, `present: false`); so the decision for this host is `retire` as soon as the lane exists.

- `repo run repo-mcp:install` cannot run next to another install: `~/.local/share/semio/repo/reinstall.lock` serialises them. The earlier install (pid 21909, log `🗑️generated/nif/install-b1.txt`) held it for 1.5 h in its native fallback compile; my attempt waited behind it and was cancelled by me. That install ended with exit 143 at 23:25. I did not get a clean install run of my own: with the lane unborn it would take the native fallback path (about 30 min compile) and end in the fallback fault 86e4f0b3, which is independent of the partition stage.
- `repo tools setup all` runs the installed sealed implementation (`implementation/421345dbf2f90e64`, built before this change; checked: it does not contain `retireFoldSafeOriginalCompilerV1`), not the live tree. Only `repo run` promotes the live tree. Hence my wiring only takes effect after the next successful install, and three `tools setup all` runs on g1-server (about 1.5 h in total) did not exercise it. Run 1 (`...T221542797Z-41154-3sdal1`) ended after 1800 s with `The tool dependencies was not set up: its step "preparing the stores" made no progress for 1800 s (1367760 steps counted)`: the dependency store preparation, not the compiler partition. Runs 2 and 3 were stopped by me while still in the same stage (they hold the dependency bindings exclusively and block other agents).
- Retirement machinery on the real partition: `repo run repo-cache-reset:cache-reset-rust` (run `20261218T011007326Z-13048-ew83ei`, promoted the live tree, passed `lease-sweep`, `cache:reset-inactive-rust:resume`, then failed in `opening`) with `Internal error: Directory partition capacity exceeded (reference c420ba58)`. So the whole-cache reset owner cannot open the 103 GB `rust` directory partition on this host today (`.cache/b/r/m` holds 3.2 GB; strict/budget envelope 103080263680 = anchor; the refusal is `admitNativeDirectoryCapacityV1` / the meter in `📁️directory/🟦️.ts`; I did not find which request exceeds the envelope: suspect the derived `maximumArtifactBytes` of the `rust` budget partition being equal to the whole filesystem (`maximumArtifactBytesAuthored:false`)). `.cache/b/r` is therefore still present. This is why the new retirement is non-fatal.
- Not verified on the host: lane birth, the retirement of `.cache/b/r` and the install without the native fallback.

## Open items for the owners

0. Retirement of `.cache/b/r` needs the reset owner to open the case-folding directory partition: fix the `c420ba58` capacity refusal (or let retirement of a fold-safe, recomputable directory partition use the resume/quarantine path without a payload reservation), then rerun `repo run repo-cache-reset:cache-reset-rust`.

1. The dependency store preparation (`setupDependencyStoreSealedV1`, 1800 s no-progress stop) is the current blocker of any `tools setup all` on g1-server; belongs to the dependency/lease lane.
2. After the lane exists, `repo run repo-mcp:install` adopts it (`compilerPartitionUsableV1` true) and the fallback is not entered; until then it uses the fallback and its post-compile `"path" property must be of type string` fault (reference 86e4f0b3).
3. `ensureMcpCompilerSubstrateV1` (`🎛️commands/🛠️dev/mcp-compiler-setup.ts`) has no caller; the MCP staging path calls `provisionDarwinCompilerSubstrateV1` directly and does not retire; only `tools setup all` retires.
4. The parallel nested design (`🌱️partition/🟦️.ts`, env `SEMIO_RUST_PARTITION_DIRECTORY`, `placement.darwin`) has no production activation (env never set) and duplicates the funded lane; one of the two should be removed.
