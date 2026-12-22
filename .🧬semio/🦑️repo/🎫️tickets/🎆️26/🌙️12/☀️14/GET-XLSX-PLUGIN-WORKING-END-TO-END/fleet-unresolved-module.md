# Fleet preflight: `process.source.unresolved-module` (Dec 22)

## Full error
`invalid process.source.unresolved-module {"file":"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🦀️.rs","module":"console"}`
from the frozen release preflight (`💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts` → `readRustSourceClosureV1` in
`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts`).
Seen on g1-m21 (start of this task), g1-m02 and g1-m10 (`repo fleet status --section=workers`), g1-m11 (local ready log).
`repo fleet why-not-ready` without a worker answered "The fleet store could not be read", and the workers section was incomplete (13 rows), so the full count is unknown.

## Cause: the module is stranded, not lost
`dashboard/🦀️.rs` declared `#[path = "🎛️console/mod.rs"] mod console;`, but `🎛️console/` is not in the tree (nor in HEAD).
`☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/handover-plan.md` lists all of `🎛️console/*` (mod.rs 654f3a2f, control.rs 99d4c436,
host.rs cc0ce61a, …) as unpublished edits of **g1-m03**, excluded "until after the install" (install scope freeze). The install is what
the orphan declaration blocks: a deadlock. The resolver is correct; nothing is misresolved.
The harvest scripts name the saved copies `/Users/ueli/.local/share/semio/unpublished-edits-2026-12-20/` (not on g1-m11; presumably on g1-server,
where the planner ran). The blobs are not in the fleet store. Nothing was reconstructed or stubbed.

## Changes
1. `🎛️dashboard/🦀️.rs`: removed the orphan half of the unpublished change (file is now identical to HEAD). The verbs also had no usage/README entries here,
   so the drift test could not have passed. **Whoever lands g1-m03's console tree must restore these lines** (the replica also delivers this removal to g1-m03):
```rust
#[path = "🎛️console/mod.rs"]
mod console;
// NATIVE_VERBS: "dashboard", "web", "tui", "cli", "preferences", …
// in run_selected, before the --help check:
    let argv = if argv.first().is_some_and(|v| v == "dashboard") && argv.get(1).is_some_and(|v| matches!(v.as_str(), "web" | "tui" | "cli")) { &argv[1..] } else { argv };
// first match arm:
        "web" | "tui" | "cli" => console::run(&root, argv),
```
2. `📓️print/🧪️tests/🥣️companion/🔬️chart-mutation-laws/🦀️.rs`: mount path had one `../` too few for `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs` (now `../../../`). Not compiled.

## Source check
`rust-source-check.ts` (this folder) runs `readRustSourceClosureV1` over every lib, bin and declared test root of the root and `🌎️hub` workspaces
(1599 roots; host cfg, features off). Run with the provisioned bun: `bun rust-source-check.ts [--production]` from the repo root.
- `--production` (no `test` cfg): 0 faults.
- With `test`: 0 faults in the hub stdio dependency closure (331 crates). Elsewhere, still open:
  - unresolved `tests` in `🦀️cargo/🛤️session/🤝️release/🦀️.rs`: stranded on g1-m03 (🧪️tests/🦀️.rs 77ad51bb, 🔣️.json 162f8309, 🐍️oracle.py 1ec625cf). Land, do not rewrite.
  - unresolved `tests` in `🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs`: mount exists at HEAD, the file is in no history and no harvest list found; not recoverable from what is here.
  - 12 `missing-input` faults (test fixtures named by `include_str!`/mounts); 3 are in the dashboard/repo closure (`incompatible-writer.json`,
    `stoppable-group-counts.json`, `workspace-projection.json`). Not investigated.
- The walk stops at the first fault of each root, so more may hide behind these.
- `missingMountedModulesV1` was dropped from the check: it ignores inline-module nesting and reports many false positives.

## g1-m21 after the change
`why-not-ready g1-m21` now says: "[green] the live tree could not be promoted and no green generation of darwin-arm64 could be adopted (incompatible)".
g1-m03 and g1-m11 showed this text before the change too. Local ready logs show promotions deferred because "tooling publication did not get 2048 MB in 300 s"
(memory), but g1-m21's own log was not read, so its cause is unverified. g1-m08 has an unrelated panic in `🔁️reinstall/🦀️.rs:46`.

## Can a fleet operation run Rust integration tests?
Yes: `test-file` routes a `.rs` test path to `cargo test … --test <name>` (confirmed with `repo test-file --dry-run`), and is a declared remote operation.
`test-rust` is excluded from the generic transport (`dedicatedCommandTokens`).
Command (not submitted):
```
repo fleet run --on g1-m21 --memory=12288 --seconds=1800 test-file --json "🌎️hub/🧩️compositions/🗄️stdio/🧪️tests/✏️editor-catalog/🦀️.rs" "🌎️hub/🧩️compositions/🗄️stdio/🤖️generated/🧪️editor-laws/💼️office/🦀️.rs" --language=en
```
Caveats:
- Needs g1-m21 ready.
- The operation is capped at 1800 s (`test-file` seconds; these paths are not in `exactTestBudgets`), while the local route budgets 8100 s per file. A cold hub build may not fit.
- The office test is under `🤖️generated/` (git-ignored); whether the worker holds the same bytes (the request pins the file sha) is unverified.
- `--memory=12288` is a choice, not a measurement (default 3072).

## Other notes
- `repo fleet mesh reach` was run once; it may probe peers over SSH. No peer was changed, no `mesh call` was made.
- `repo test-file …/📥️source/🏭️generated-owner/🧪️tests/🟦️.ts`: 7 pass, 0 fail. The source check itself was run with the provisioned bun directly.
