# Target Cache Audit

Read-only source and lease audit, 2026-11-05. No graph setup/build/native launch.

## Current Target

Lowpoly test-runtime now explicitly selects semio-framework-plugin-command. Target authored inputs are default,^default and Lowpoly plugin subtree. Default is hub Lowpoly subtree plus package root. Command crate is transitive compilation dependency, but its cfg(test) sources/fixtures are a new selected test surface.

## Graph Source Evidence

Build inference project-assembly/🟨️.mjs nativeTargetRunsTestsV1 treats test-prefixed names as tests. nativeTargetInputsV1 replaces broad default/^default with nativeTestSources/^nativeTestSources while preserving explicitly authored other paths.

Native manifests inference:282-288 maps ^nativeSources and ^nativeTestSources to dependency nativeSources. Precision crateDirectoryPatternsV1:241 distinguishes named crate tests from dependencies compiled without cfg(test). Therefore ordinary transitive graph dependencies do not alone prove command crate unit/limit.json are hashed as test inputs.

Precision router extraction can discover literal package lists and include selected crate tests, but no Lowpoly-specific router precision rule was found in current rules. No actual graph was generated because dependency publication remains blocked. Hence no verified actual target hash expansion is claimed.

## Recommendation

Add explicit authored command owner source glob to test-runtime inputs, e.g. {workspaceRoot}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/**/*, so native broad-group replacement retains it and new unit/fixtures cannot stale-hit. Narrow runtime subtree plus declaration op-binary owner is possible, but whole concise command owner is clear and captures future command unit fixtures. Root owns decision/edit. Later repo inputs @semio-tech/lowpoly-plugin:test-runtime can verify actual resolved graph once canonical prerequisites publish.

## Native Lease Snapshot

repo leases status --json at1793841487074 and follow-up identified our agent01a1a857-47c1-7090-9cef-1e72a701aaea: PID6260, parent42100, cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path Cargo.toml -p semio-framework-plugin-command --lib. Holds orchestration/tooling/compiler image and rustup shared leases; phase resource-directory-admission:v1. Parent machine admission cargo42100 had1job,2772MBreserved,413MBobserved. Lease diagnostics do not contain external tool session57735, so association is by unique current command/agent rather than direct tool-session proof.

## Safe Read-Only Diagnostics

repo doctor --only=dependencies --json
repo leases status --json
repo inputs @semio-tech/lowpoly-plugin:test-runtime (may require canonical graph prerequisites; not run in this audit)

## Verified Correction

Root applied and source recheck confirms explicit command owner glob is now the fourth test-runtime input; RuntimeTestScript package list begins semio-framework-plugin-command. This resolves the identified missing explicit test-source cache coverage. No graph setup was started.
