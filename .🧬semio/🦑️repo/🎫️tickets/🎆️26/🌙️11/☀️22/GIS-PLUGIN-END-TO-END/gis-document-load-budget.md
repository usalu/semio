# GIS document load exceeds its wall budget: root cause and fix

Status: root cause shown by a live profile of the running MCP host. The fix is in the build policy data. The rebuilt host was NOT built or measured (the repo capacity gate starved every build request, see Verification).

## Symptom
`artifact_create` of `s.gis.gismap` works. The next `action_invoke` loads the document and fails with `BUDGET_EXCEEDED ... 466 polls in 210 s, last Running 5416/5426`. Terrain (3 KB) fails the same way (`guest poll reached its wall budget`, about 2e9 fuel in one poll). The failure is therefore not specific to Map.

## Evidence
1. The host process (`semio-os-mcp`, pid 10869) ran at 90 to 100% of one core for 14 minutes. The CPU is the host, not the guest.
2. `sample` (two runs, about 5 s and 8 s, `scratchpad/sample1.txt` and `sample2.txt`) shows no interpreter or guest frames in the top of stack. The top is host framework bookkeeping: `_platform_memmove` about 40%, then `semio_framework_job_context_ledger`, `value_retirement_frontier`, `value_paged_list`, `job_context_step`, `value_control_contract`, `plugin_host_wake_*`.
3. Those frames are the signature of `opt-level = 0`: tiny generic helpers are separate hot functions (`Option::map_or`, `Ord::max`, `Rev::next`, `RangeInclusive::next_back`, `Option::as_ref`), and the 40% memmove is un-elided by-value moves of large structs inside the monomorphised `GuestPollSession::acknowledges` closures.
4. `profile.prototype` for native targets is `optLevel 0` (`🧬️schema/🔣️.json`, `prototype-native`). Hot crates are raised to 3 only by exact package name in `📋️constraints/🔣️.json`. Of the symbols above, `job-context-ledger`, `value-retirement-frontier`, `value-paged-list`, `job-context-step`, `framework-kernel`, `framework-async`, `job-native-decode`, `value-retirement-contract`, `plugin-host-wake-driver`, `plugin-host-wake-root`, `plugin-actor-input`, `os-mcp-plugin-runtime` and about 20 more were missing, so they ran at 0. Earlier optimisations (fold quote, escrow ordering, slot scans) removed work but the per-host-call cost stayed 10 to 50 times too high (about 3 M instructions and 29 host-call slices per hydration step, 0.45 s per poll).

## Why cancel does not settle
The guest does honour cancel: the `CancelDocumentArchiveLoad` is a normal command and the load then retires the already folded history through the same bounded, accounted ladder. That retirement costs the same per unit as the load (5416 retained units at about 0.45 s per poll), so it cannot finish in the 60 s settle window. After the fault, `discard_instance` runs `close_poll` (`block_on`, no deadline), which retires everything again: the live host was still in `close_poll -> close_slice -> drive_inner` 14 minutes after the failure (sample 2). Both are the same slow per-step host cost, so the throughput fix shortens both. The unbounded blocking close is a separate remaining risk (see Open).

## Fix
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/`:
- `📋️constraints/🔣️.json`: opt-level 3 rows for the 34 hot native packages above, in the groups whose lock file contains the package (repository 85, framework 79, runtime 113, streaming 85 native rows).
- `🧬️schema/🔣️.json`: `maximumSelectors` 256 to 512. Prototype wasm renders also carry the native rows, and the repository group would otherwise exceed 256.
- `🧪️tests/🟦️.ts`: new law `native prototype host crates on the guest poll and retirement hot path compile at opt-level 3` for the three workspace owners (data driven from the authored policy, Rust twin reads the same JSON).
Side effect: the same rows raise those crates in prototype wasm renders to 3 (from `s`), which also lowers guest instruction counts.

## Verification
- `bun test` of `🧪️tests/🟦️.ts` (run directly with the cached bun, because `repo test-file` waited 15 min in the capacity queue and never started): 23 pass, 1 fail. The failure is `native Hub release verifies the authored TXT and Map Editor codegen settings`, a release codegen list that other workers' uncommitted edits changed (`plugin-actor-input-*`, `stdio-semio-*-member`); it does not read the rows added here.
- Not measured: wall time after a rebuild. The expected result is a large cut of the 0.45 s per poll; if a rebuilt host still exceeds the budget, re-run `sample` against it first.

## To pick up the fix
The running server (started 19:39) is the old binary and must be replaced:
1. `repo run @semio-tech/framework-os-mcp-rs:build --configuration=prototype` publishes the host under `.cache/b/r/m/published/<owner>/prototype/semio-os-mcp`.
2. Republish the GIS component model with the prototype publication path (launcher `repo dev mcp stdio os --catalog ... --catalog-target @semio-tech/s-dev-composition:generate`), because the wasm renders changed too.
3. Restart the MCP server (`/mcp` reconnect). The launcher never hot-swaps (`mcp-gateway-hot-swap.md`). Kill pid 10869 if it is still closing.
Build with one cargo, parallelism 3, after `memory_pressure`.

## Open
- `discard_instance` closes with an unbounded `block_on` retirement; a cancelled load can block the serve thread for as long as the load took. It should become a stepped, deadline-aware close (return the fault now, finish retirement in the background).
- Interpreter and ledger work per host call is still about 3 M instructions per hydration step. Opt-level 3 does not change that count; reducing it is the structural follow-up listed in `gis-cold-hydration-profile-followup.md`.
