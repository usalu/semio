# Read-only aj registry and lock drift review, 02:52 UTC

## Build-owner registry

The aj part 06 descriptor pins old base `becc347636473896aea89514355898ce162b6948df18fdc7947e0e710ce08549` and after `740f2e38adbe87ed52873401c169835a131cb477542fc129f57c6be475897f15`; its digest-addressed object matched after. Current live is `d4bad0bdeaa1025959cbc50d6365f7a701d36e846bcd081c796c0f6c08daa5e0`. The exact old-base bytes were reconstructed in memory by filtering the 92 aj-only names from the staged result, retaining order and metadata, and serializing with two-space JSON and a trailing newline; their SHA-256 exactly matches the complete stage base pin. The old base has 6,018 rows; old staged result 6,110; live 6,056. All 6,018 common old-base rows and both non-owner metadata fields are unchanged. Live adds exactly the 38 rows listed below and removes or edits no old-base row; aj adds 92 other rows.

A deterministic in-memory replay is: retain the exact current live rows and metadata in their original order, append the 92 aj-only rows in UTF-8 byte name order, JSON serialize with two-space indentation and a final newline. The candidate has 6,148 rows and SHA-256 `97a5ccd22fb968ae01a420a0b7d8f3e1f6288caba20c5b8ad936deffa0d0192d`. No duplicate name, root, manifest, declared package, or native root was found. All 92 staged-only manifest bytes exist in the held pool and declare the stated names; this is a point-in-time check, not a complete current cumulative tree-law run.

The following 38 additions have neither their ownership root nor manifest on live, none are aj stage writes or deletes, and none exist in pool-0. Git check-ignore returned no ignored manifests and git ls-files found no tracked files below their roots (`20261230T025153553Z-12841-an4z3r`). The registry consistency implementation reports `missing-root` when the manifest is not ignored, and its normal settle may remove absent, untracked roots. These rows may be concurrent work; no evidence here establishes whether their sources are forthcoming. Preserve them in replay; do not delete, automatically settle, or assert taxonomy validity. Resolve their provenance and rerun the canonical registry law against the complete cumulative cut before any admission. No registry or stage was changed.

| Owner | Missing owner root |
| --- | --- |
| `@semio-tech/process-checkout-stamps-rs` | `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔏️stamps/📦️packages/🦀️rust` |
| `@semio-tech/repo-commands-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📇️commands/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-fleet-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/📡️fleet/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-gateway-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🛂️gateway/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-host-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🖥️host/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-kernel-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🧠️kernel/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-projects-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🗂️projects/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-terminal-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/⌨️terminal/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-view-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🪟️view/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-console-web-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console/🌐️web/📦️packages/🦀️rust` |
| `@semio-tech/repo-dashboard-mobile` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📱️mobile` |
| `@semio-tech/repo-outcome-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚥️outcome/📦️packages/🦀️rust` |
| `@semio-tech/repo-snapshot-lane-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📦️packages/🦀️rust` |
| `@semio-tech/repo-tree-index-rs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📇️tree-index/📦️packages/🦀️rust` |
| `semio-framework-process-job-limit` | `🧰️framework/🔨️modules/🏃️process/🪓️termination/🧱️job-limit/📦️packages/🦀️rust` |
| `semio-framework-replica-walk` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚶️walk/📦️packages/🦀️rust` |
| `semio-framework-repo-broken-sweep` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💥️broken/📦️packages/🦀️rust` |
| `semio-framework-repo-cache-gc-decision` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚖️cache-gc-decision/📦️packages/🦀️rust` |
| `semio-framework-repo-cache-gc-reader` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔭️cache-gc-reader/📦️packages/🦀️rust` |
| `semio-framework-repo-cargo-source-set` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🦀️source-set/📦️packages/🦀️rust` |
| `semio-framework-repo-compile-health-plan` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health/📦️packages/🦀️rust` |
| `semio-framework-repo-compile-health-ports` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏥️compile-health/🔌️ports/📦️packages/🦀️rust` |
| `semio-framework-repo-dashboard-terminal-blockers` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🚧️blockers-view/📦️packages/🦀️rust` |
| `semio-framework-repo-dashboard-terminal-flow` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🌊️flow/📦️packages/🦀️rust` |
| `semio-framework-repo-dashboard-terminal-work` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🏗️work/📦️packages/🦀️rust` |
| `semio-framework-repo-dashboard-terminal-work-read` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🏗️work/📥️read/📦️packages/🦀️rust` |
| `semio-framework-repo-developer-tools` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🛠️developer-tools/📦️packages/🦀️rust` |
| `semio-framework-repo-fleet-facts` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🔄️facts/📦️packages/🦀️rust` |
| `semio-framework-repo-graph-input-precision` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🎯️input-precision/📦️packages/🦀️rust` |
| `semio-framework-repo-graph-inputs` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚚️input-inference/📦️packages/🦀️rust` |
| `semio-framework-repo-graph-native-stage` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧱️native-stage/📦️packages/🦀️rust` |
| `semio-framework-repo-preflight-command` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️preflight/⌨️command/📦️packages/🦀️rust` |
| `semio-framework-repo-remote-cache-client` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🔌️client/📦️packages/🦀️rust` |
| `semio-framework-repo-remote-cache-evidence` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🧾️evidence/📦️packages/🦀️rust` |
| `semio-framework-repo-removal-door` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚪️removal-door/📦️packages/🦀️rust` |
| `semio-framework-repo-returns` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/↩️returns/📦️packages/🦀️rust` |
| `semio-framework-repo-rust-change-graph` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️rust-change/📦️packages/🦀️rust` |
| `semio-framework-repo-semio-engine` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/📦️packages/🦀️rust` |

## Managed Cargo locks

The exact prior bytes were read from the held `pool-0` and hashed; the live bytes were read independently. aj excludes these locks from source objects and the plan pins their old base values: there is no staged after lock digest to report. Cargo must regenerate the cumulative lock slice through its managed operation from the new live base; do not hand-edit or substitute the old copy. Changes below are package identity and dependency-edge differences; they do not prove source compatibility, correctness, or MSRV.

### `✏️s/Cargo.lock`

Old `805d23d4b5b59f8c67c0511221b442cbdd64787ade371a17268ce418e7621de4`; current `8f004ad1ed3b346714313b8fd68651e1351a31ac27ec781775b9e0be17495747`. Package identities 3637 → 3638, additions 1, removals 0.

- Added `semio-plugin-decl-media-ingress@0.1.0` (local), dependencies: `semio-framework`, `semio-framework-hash`, `semio-framework-job`, `semio-framework-replication-command-ingress`, `semio-framework-value`, `semio-framework-value-persistent`, `serde_json`.
- `semio-plugin-decl-media`: added `semio-plugin-decl-media-ingress`; removed `semio-framework-hash`, `semio-framework-replication-command-ingress`, `semio-framework-value-persistent`; other changed fields none.
- `semio-s-plugin-block-exchange`: added `semio-framework-job`, `semio-framework-replication-mutation`, `semio-framework-value`, `semio-s-plugin-block-hubs`; removed none; other changed fields none.

### `🌎️hub/Cargo.lock`

Old `fa9ea6c22ef5c17b6d23d6edbdffa2446d41cde3067e35c38c3f03bd2cd6782f`; current `0b13724fb7ace6365cd485e90e4374bb84cc50fb14c1560f5f9f9cd4974a2560`. Package identities 5290 → 5293, additions 3, removals 0.

- Added `semio-plugin-decl-media-ingress@0.1.0` (local), dependencies: `semio-framework`, `semio-framework-hash`, `semio-framework-job`, `semio-framework-replication-command-ingress`, `semio-framework-value`, `semio-framework-value-persistent`, `serde_json`.
- Added `semio-s-artifact-energy-model-editor-file-transfer@0.1.0` (local), dependencies: `semio-framework`, `semio-framework-diagnostic`, `semio-framework-io-base64`, `semio-framework-value`, `semio-plugin`, `semio-s-artifact-energy-model-editor-commands`, `semio-s-artifact-energy-model-editor-results`, `semio-s-artifact-energy-model-export`, `semio-s-artifact-energy-model-import`, `semio-s-artifact-energy-model-session`, `semio-s-artifact-energy-model-snapshot`, `semio-s-plugin-energy-engine-model`, `semio-ui-locale`.
- Added `semio-s-artifact-shooting-mesh-interchange@0.1.0` (local), dependencies: `semio-framework-mesh-engine`, `semio-framework-pack-json`, `semio-framework-replication`, `semio-framework-value`, `semio-s-artifact-shooting-shooting-inferences`.
- `semio-plugin-decl-media`: added `semio-plugin-decl-media-ingress`; removed `semio-framework-hash`, `semio-framework-replication-command-ingress`, `semio-framework-value-persistent`; other changed fields none.
- `semio-s-artifact-energy-model-editor`: added `semio-s-artifact-energy-model-editor-file-transfer`; removed `semio-framework-io-base64`; other changed fields none.
- `semio-s-artifact-shooting-shooting-tests-dims-sun`: added `semio-s-artifact-shooting-mesh-interchange`; removed none; other changed fields none.
- `semio-s-plugin-block-exchange`: added `semio-framework-job`, `semio-framework-replication-mutation`, `semio-framework-value`, `semio-s-plugin-block-hubs`; removed none; other changed fields none.

All listed deltas were computed with Python TOML parsing against exact pinned bases. Recheck all hashes immediately before any proposed rebase; these files can change while others work. No lock resolution, build, source or stage mutation was performed.
