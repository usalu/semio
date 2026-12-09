# Rust status of the CAD plugin (final)

Launcher: `~/.local/share/semio/launcher/bin/repo` first on PATH (the stale 1.0.0 launcher throws "exact managed workspace Source binding required"). Runner: `📜️run-cad-rust-chain.sh <id> <steps...>`. It runs one `repo cargo --store=shared --configuration=prototype -- ...` at a time and retries infrastructure failures after 60 s.

| Workspace / crate | Command | Verdict | Log |
|---|---|---|---|
| `semio-cad-mutation-bridge` | `test --no-fail-fast -p` | PASS, 3 of 3 | `bridge-20.log` |
| `semio-os-infinite-world-model`, `-bridge` | `test --no-fail-fast -p ...` | PASS: 6 unit + 21 integration, 0 failed | `world-33.log` |
| artifact workspace: `cad-cad`, `-interaction`, `-inferences`, `-transformation`, `-interaction-spec` | `test --no-fail-fast -p ...` | PASS: 72 passed (1 + 26 + 24 + 7 + 14), 0 failed. The interaction crate's 24 tests include the three that failed before the fixes | `artifact-43-verdict.log` |
| structure (`aec-structure`, `-component`) | same | PASS, exit 0, 0 failed | `structure-44.log` |
| building (`aec-building`, `-component`) | same | PASS, 9 passed, exit 0 | `building-44.log` |
| spatial (`spatial-shape`, `-component`) | same | PASS, exit 0, 0 failed | `spatial-44.log` |
| energy (`aec-energy`, `-component`) | same | PASS, exit 0, 0 failed | `energy-44.log` |
| dev cad guest wasm `semio-s-dev-cad` | `check --target wasm32-unknown-unknown --lib -p semio-s-dev-cad` | PASS, exit 0 | `guest-44.log` |

## Fixes (root causes)

1. `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs`: the test `renderer_world_consumers_use_only_fixed_intent_ingress` banned every `pub fn handle_world3d_pointer_button`. The host's test-only entry point (`#[cfg(any(test, feature = "testkit"))]`) is used by many host tests. The assertion now requires the testkit gate on every declaration. A production export is still refused.
2. `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗂️catalog/✂️shape-edits/🦀️.rs`: the hand-maintained `INTERACTIONS` include list lacked `🧴️volume.json` (`measure.volume`). The embedded catalog had 62 entries against 63 assets on disk, which failed `every_interaction_asset_on_disk_is_embedded`, `every_interaction_commits_the_result_its_fixture_declares` and `every_model_definition_interaction_drives_to_a_commit_outcome`. I added the entry.
3. `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs`: `catalog_lists_every_model_definition_asset` pinned 37 `spatial.shape` interactions. The asset folder holds 38 files, including volume, so the pin is now 38.

## Environment problems (not code)

- `world-20.log` `exit 101`: a `wgpu-core` rustc child was SIGTERMed by a cancellation, not a test failure.
- The host kernel-panicked at 09:31 from memory overcommit (`host-crash-2026-12-06.md`).
- The stale 1.0.0 launcher failed every `repo` command with "exact managed workspace Source binding required".
- A transient `relieve_original_stock` E0599 in `semio-framework-job-worker` came from a peer's in-flight edit. It disappeared on a fresh snapshot (the method exists in the job context crate).

## Follow-up: "exit 1 after drift" investigation

- Chain-script hack reverted: `📜️run-cad-rust-chain.sh` no longer accepts a nonzero exit.
- No code path turns live-tree drift into exit 1. The final code of a snapshot run (`📸️snapshot/🟦️.ts`, `code||(publishFailed?1:0)`) is the child's exit code, or 1 only after `output.failed`, `bless.conflict`, `bless.refused` or `bless.failed`. Each prints its reason in every language. The `verdict.void` drift notice (en and de, `📸️snapshot/📖️texts/🔣️.json`) never changes the code. The door returns `outcome.code` unchanged.
- Direct probes: `repo cargo ... test -p semio-cad-mutation-bridge` with 26 changed live files (first: `Cargo.lock`) gave 3 tests ok and `rc=0`. `repo test-file` on the snapshot tests gave 1 passed, 3 live files changed, `rc=0`.
- The "exit 1" I reported for the artifact run was never observed. I inferred it from a missing `exit` line and stopped the chain a few minutes after the "Result is bound" line, during run teardown. The artifact log had been deleted by the time I looked. I cannot reproduce a silent exit 1, so I made no defect fix.
- The only exit 1 seen with an explanation was `world-33` ("sealed front door did not start", exit 75 path), which already prints its reason.
- Regression test added in `📸️snapshot/🧪️tests/🟦️.ts`: "a successful root run whose live tree drifted stays exit 0 and prints the drift verdict in both languages". It passes through `repo test-file` (rc 0).

## Artifact workspace rerun (gap closed)

`📜️run-cad-rust-chain.sh 50 artifact` (no acceptance hack) wrote `🗑️generated/artifact-50.log` and ended with `exit 0` (chain rc 0): 72 passed, 0 failed across the five crates. The run needed a full recompile (about 70 minutes), not a warm cache.
