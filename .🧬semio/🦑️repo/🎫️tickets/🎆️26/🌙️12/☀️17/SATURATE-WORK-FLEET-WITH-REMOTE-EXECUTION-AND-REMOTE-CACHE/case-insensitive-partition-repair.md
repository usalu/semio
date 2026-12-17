# Case-Insensitive Partition Repair (analysis, in progress)

## Cause
`Case-sensitive host filesystem required for a directory partition` (reference 21d6df69) is the `caseInsensitive` refusal of
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json`.
On darwin the Rust compiler store (`🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts`,
`withRepositoryCompilerStoreOwnedV1`) admits only a case-sensitive partition (`DARWIN_RUST_COMPILER_SUBSTRATE_V1.caseMode`).
The ordinary `rust` partition is a directory partition whose `prepareVolume` is a no-op on macOS, so on default (case-insensitive) APFS
`allocateNativeDirectoryV1` records `caseFold: insensitive` in the anchor (a fold-safe refusal), and the compiler admission then refuses it.
The `dependencies` stage (m16 `dependencies 3/5`, `repo run repo-mcp:install`) reaches that admission and fails.
A directory cannot become case-sensitive on macOS; only a mounted APFSX volume can (the `mounted-image` backend / the funded child placement
`repositoryFundedDarwinCompilerPlacementV1`).

## State of the fix (not landed by this ticket)
Another agent (ticket GET-PROCESS-WORKING-END-TO-END, notes `darwin-rust-provisioning-20261217.md`, `dependencies-early-compiler-case-preflight-20261217.md`)
is building the funded APFSX birth lifecycle (`compiler/🍎️substrate/🌱️birth`, `📍️layout`, `🔗️mount`) plus an early fail-fast preflight.
Its production caller (concrete funded birth port, attach, publish, cleanup, and transition of an already published fold-safe partition) is
still missing, and the 96 GiB compiler envelope exceeds the 32 GiB single-image cap. Landing a parallel provisioning path from here would
collide with that live refactor, so no source was changed by this ticket.

## Reinstall attempts (task 3)
`repo run repo-mcp:install` was run repeatedly. First failures were "half written module" promotion errors and exit 75 (`busy`) caused by
other agents editing schemas live; a later attempt promoted a sealed snapshot and queued for capacity. See verification below.

## Verification status
- Install attempt 3 (background, log `🗑️generated/install3-$i.log`) passed live-tree promotion and capacity admission, passed the dependencies stage
  without the 21d6df69 refusal (the release path printed that the case-sensitive compiler partition is unavailable and fell back to a machine-local
  native cargo build), and was still compiling after ~51 min (`repo:install` phase, ~42 min). `~/.local/bin/repo` was still the Dec 16 binary at that time.
- No limiter ("last one is too recent") was hit.
- Pending: confirm `repo doctor --only=tools` no longer reports `stale-binary-contract` once the install finishes; then
  `repo fleet why-not-ready m16`. m16 still reported `dependencies 3/5 ... 21d6df69` before any change.
- Delete `🗑️generated` after the install finishes.
