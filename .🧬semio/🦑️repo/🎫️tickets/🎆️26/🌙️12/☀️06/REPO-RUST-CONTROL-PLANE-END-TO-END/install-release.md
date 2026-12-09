# Install always publishes the optimized release build

## Cause
`repo-mcp:install` had no declared build mode, so a plain `repo run repo-mcp:install` resolved to the default (prototype). `nativeRepoPublicationV1` then published `bin/prototype/repo` (232 MB debug build) to the PATH.

## Design
The install target declares release as its fixed build mode (`metadata.semio.buildMode.fixed = "release"`, the existing schema-first mechanism of the project graph):
- The planner resolves `repo run repo-mcp:install` to `repo-mcp:build:release` then `repo-mcp:install:release`, whoever launches it. The Rust self-reinstall (`reinstall.json`), the ready supervisor (`running.json` / ready schema stage `repo-mcp`) and humans need no flag and keep the same command line.
- `repo run repo-mcp:install:prototype` is refused by the plan (fixed mode conflicts with the requested mode).
- `setup` depends on the install, and a plan has a single build mode, so `setup` is fixed to release too (root `📋️project.json`).
- Scheduler: the machine-wide identity (`machineWideIdentityV1`) maps `run repo-mcp:install` and `run repo-mcp:install:release` to one single-flight key (`scheduledKeyV1`, python oracle and fixture row `q-install-release` updated). The key of the bare spelling is unchanged.
- Defence in depth, no prototype publish path remains: `InstallScript` throws for any non-release publication (EN/DE text), and the Rust publish dispatch (`publish_invocation`) no longer accepts a `prototype` mode.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📋️project.json` (install fixed release)
- `📋️project.json` (setup fixed release)
- `.../🔌️mcp/📥️installation/🟦️.ts` (refuse non-release)
- `.../🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs` (no prototype publish)
- `.../🔌️mcp/📥️installation/🧪️tests/🟦️.ts` (existing mocked flow moved to release; new test failing before the fix)
- `.../📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts`, `.../🗓️scheduler/🧪️tests/🛫️single-flight/{🔣️.json,🐍️.py}`

## Verification
- Sealed generation 18 (install edit only): `repo run repo-mcp:install --dry-run` planned `repo-mcp:build:release` then `repo-mcp:install:release`.
- Generation 19: `repo run repo-mcp:install:prototype --dry-run` is refused: "Conflicting build modes: prototype, release (fixed by target: repo-mcp:install=release)" (EN/DE).
- `repo run setup --dry-run` failure ("Canonical build task identity required") is not caused by pinning setup to release. `buildInvocationGraphSelectionV1` (`🕸️graph/🚪️admission/🟦️.ts`, line 335) requires a `project:target[:configuration]` identity (two or three parts) for `run`, so the bare name `setup` is refused before any mode is considered. The canonical spelling is `repo run workspace:setup`. A fixed mode does not enter that check (it only reads the argument text), so no code change was needed there.
- `repo run workspace:setup --dry-run` passed the identity check and reached "Planning 1 targets"; it is queued behind the `native-fixed-image` lock held by another agent (13+ min), log `dry-workspace-setup.log`, marker `done-ws`.
- Pending, queued behind a host lock and capacity: `repo run repo-mcp:test-install` (log `🗑️generated/install-release/test-install.log`, marker file `done`), and the dry run of install on generation 19.

## Capacity
Not measured: the host was saturated (door.capacity waits, 2303 MB per dry-run). The release build path is the one that was admitted for `repo-mcp:build:release` before (generations of 15 to 35 MB); no estimate was skipped or changed.
