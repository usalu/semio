# VR2 Result (12/11)

## Done
- Resolved package names: semio-ui-contract, semio-ui-contract-builder, semio-ui-declaration (retained graph / `idle_presentation`), semio-ui-wgpu-paint (name exists; manifest under `🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/📦️packages/🦀️rust`), semio-plugin (`🛍️products/💻️os/🔨️modules/🔌️plugin`).
- Root cause of the IDL-era "serde_json unresolved" and "package ID did not match": root `Cargo.toml` `members` lists NO `🖱️ui` crate; they are only workspace path-deps. Root-workspace `check --tests -p <ui crate>` therefore drops their dev-dependencies (Cargo.lock has no dev-dep rows for semio-ui-contract-builder although its Cargo.toml declares serde_json + semio-ui-contract-presentation). All 24/43/41 errors in contract/builder/declaration test builds are `serde_json` / `semio_framework_value_testing_{admission,allocator}` / `semio_framework_*` unresolved crates: environmental, not caused by `presentation`.
- Reran per-crate `--manifest-path` check of the builder; it never left the capacity queue ("Waiting for capacity ledger", ~1.5 h, host overloaded); I killed my own queued process.
- IDL's "cargo running" note in result-idl.md is stale: that run never completed (result-idl.md untouched; this file supersedes it).

## Verified-by
- Only evidence: library (non-test) compile of the changed crates gave no non-dev-dep errors in the multi -p run (all errors were unresolved dev-dep crates in test targets).

## Not done (nothing below was run)
- `check --tests` / tests of contract, builder, declaration, wgpu-paint, semio-plugin with a working workspace (needs `--manifest-path` per crate or making the ui crates members + `repo dependencies lock`; `dependencies lock --scope cargo` fails "Declared current lock scope required").
- `repo run @semio-tech/ui-contract-rs:generate` and schema-projection equality / contract typed-wire TS tests: not run; generated TS mirror still IDL's hand edit.
- No repo tooling changed: no INSTALL REQUEST.
