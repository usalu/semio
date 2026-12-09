# Release Job Receipt Input Coverage

## Observed omission

The captured Play pipeline declares a single gated output, `flow-wasm`. Its job has no `after` prerequisites and its cwd is `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust`. The release node hashes this directory and ungated prerequisite directories only. The actual command is `repo ../../🏗️build/📜️script.ts wasm`; the script lies outside that cwd and reads the flow Rust package and component outside it, plus imported build and publication code. A change to any such Source can leave the phase key unchanged and allow a stale `browser/release/flow` witness to be reused. This is a cache-correctness risk, not an observed failure of the current run.

## Root roles and smallest candidate

`nativeBuildPipelinePlanV1(repoRoot, …)` resolves each job cwd under its `repoRoot`. The component driver may separately authenticate a nested component cut as `sourceRoot`, but projects only Cargo pass manifests into it; it does not project the job cwd. Thus the nested component digest cannot authenticate the files the jobs execute. In the current run the job checkout is the outer source lane `/Users/ueli/.lv/o/3f08/s/source-bf30dda1`, whose run receipt names digest `sha256:3e68f35c681f0a265ee31c9066e1bf2847dbdb63050745b12feda1fa9242113d`; the earlier component cut was a distinct checkout.

A conservative candidate is to add the authenticated digest of the *actual job execution checkout* to every gated node’s existing direct-source input hashes, leaving the direct roots, recipe, toolchain, lockfile, prerequisite keys and output witnesses intact. A whole-checkout digest deliberately invalidates more jobs than necessary but covers Source outside a job cwd. The extra hash changes old phase keys, so previous incomplete receipts will not match. Generated data, mounted stores, environment, tool identities and prerequisite outputs still need their own declared keys and dependency edges: a source snapshot seal does not cover them. A later source-closure proof could narrow invalidation.

## Authentication needed before implementation

For a snapshot job checkout, use the held original run-source authority and its receipt only after proving the receipt digest names the exact physical checkout from which the job cwd and script actually execute. The repository has `snapshotPlanRootsV1` and `snapshotReadHeldV1` for receipt/root checks, but the driver currently does not carry a dedicated job-checkout proof into its receipt hook. Confirm its custody and immutability for both run-source modes and nested callers; do not treat a copied environment marker, an unrelated inner component proof, or a lexical path match as sufficient.

For a live job checkout there is no equivalent immutable run-source digest merely from `sameCallerCheckoutV1`: it establishes checkout identity, not stable contents. Either capture and hold an authenticated execution snapshot and make the job really execute there, or compute an admitted stable Source closure with observation and recheck held through execution and receipt settlement. Until one of those is available, refuse phase reuse for live jobs; do not promote an unverified, concurrently changing whole-tree scan into a cache authority. These are design directions, not an implemented change.
