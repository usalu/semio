# Icon Projection Candidate

`🗑️generated/icon-projection.guarded.patch` stages six files: asset builder emits a compile-time TypeScript icon-name declaration from the same sorted IDs as the Rust enum; framework metadata includes that generated declaration; the two generated declarations are staged; a Rust test compares the projection with the neutral shortcode catalog through serde_json; framework-rs source inputs include the declaration and fixture. No runtime library dependency is introduced.

A guarded `patch --dry-run -p1 --batch --forward` passed all six files. Independent Python JSON parsing verified the 291 catalog IDs equal both actual TypeScript asset keys and Rust enum serde names. The staged builder source parsed using Bun Transpiler without writing live source. No Rust/TypeScript build or actual codegen has been run.

After review and a fresh dry-run, apply via repo-executed patch and run `repo run @semio-tech/assets:build`, then `repo run @semio-tech/framework-rs:generate` and the relevant framework tests and renderer typecheck. The candidate must be checked against any concurrent edits before apply.

## Live Source Follow-up

The live icon declaration matches all 291 neutral JSON catalog entries in order, independently parsed with Python. Live projection SHA-256 `69bfdbc38c5d5bd731a82647a833da3d9f52c2ef5f5984fafa9e72e5eef0289a`; declaration `37306ee9b33e92b8f323acbcca8e85eac4435479be6fc7d24f456ef47b899d48`; checked-in manifest `2d0f56fc063b0008bb3f2aa111172b15f24d28803d5c241a6defac88f1faccb8`. A ticket-generated Rust wrapper imports the real live projection by path, compares its complete rendered output with the manifest, and checks 291 entries. Execution was not achieved: `repo tools exec --light rustc` entered the cargo capacity gate requesting 3584 MB, with 4311 MB additional headroom needed. The owned wait was cancelled without bypassing admission. Thus native full-manifest equality remains unverified.

The later approved pinned native route succeeded: `repo tools exec --light rustup -- which rustc` identified nightly-2026-07-20, and a repo light Bun helper invoked that rustc on the ticket witness. The compiled executable imported the actual live schema projection by path, passed its validator, compared the entire rendered TypeScript byte-for-byte with the checked-in manifest, and verified 291 entries. The independent Python neutral catalog comparison also passed. No source was copied or production files edited.
