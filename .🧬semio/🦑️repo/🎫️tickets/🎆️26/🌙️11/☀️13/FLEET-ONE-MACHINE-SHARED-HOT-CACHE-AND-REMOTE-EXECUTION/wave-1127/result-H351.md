# H351 result: Rust gate misses plugin-workspace sources (11/30)

## Root cause
`landTouchedCratesV1` (land/🔬️gates/🟦️.ts) took, for each `.rs`/`Cargo.toml` path, the nearest ancestor `Cargo.toml` that has a `[package]` name. Plugin sources are mounted into their crate from outside the manifest directory (`#[path]` from `📦️packages/🦀️rust/src/lib.rs` into e.g. `🧬️schema/🦀️.rs`); above such a file there is only the virtual workspace manifest (no `[package]`), so no crate was found, the list was empty and the gate printed `skip.rust`. The ownership graph of `🦀️rust-change` (mounted roots, workspaces) already knew the owners; the land predicate did not use it. Probe on live: the 46 .rs files of H287/stage-1 resolve to 42 crates through the graph (0 unowned) and to 0 through the old predicate. `Cargo.lock` was not a Rust input at all.

## Fix (stage)
- rust-change/🟦️.ts: `rustOwnersOfPathV1` / `rustTouchedCratesV1`: owner crate (directory or mounted root) of a source, build script or manifest; `Cargo.lock`, a workspace manifest or a source no crate owns select every member of the nearest workspace (indirect: classified unresolved, dependents checked). `rustClassifyV1` uses it, so the gate itself no longer sees zero touched crates for these paths.
- land/🔬️gates/🟦️.ts: `landTouchedCratesV1(overlay,changeset,limits,root=overlay)` uses the graph of the overlay and, for paths it cannot own (plugin trees are linked, deleted crates), the live graph. Cargo.lock added to `rustExtensions` (land/🔣️.json), which also makes the overlay take the Rust roots.
- land/🔁️recheck/🟦️.ts passes the live root.
- Tests: rust-change/🧪️tests/🚉️land/{🟦️.ts,🔣️.json,🐍️.py}: language-agnostic fixture (root workspace + plugin workspace, emoji path, 🦀️.rs mounted outside the manifest dir, lock, virtual manifest, deletion, no-Rust input) + Python oracle; asserts crates and that the rust row is not skipped. Existing land test moved its fixture crate under the policy root ✏️s (crates outside the roots were never checkable by the gate).

## Proof (copy-only overlay, APFS clone, no symlink to live; stage bases equal live before and after)
- New test fails on live code (`plug-a` expected, [] received), passes on stage (3 pass in the file, 31 expects).
- rust-change tests, ownership tests, land tests, land inputs/admission: 101 pass, 3 fail; the same 3 fail identically on unmodified live code in the partial overlay (typecheck real-compiler test, overlay-inputs test, closure test: overlay lacks the full checkout).

## Open
- A crate outside the policy roots (✏️s, 🧰️framework, 🌎️hub, 🎓️teaching) is still not selected (the gate cannot build its graph either).
- A root `Cargo.lock` change now selects the whole root workspace: above the 400-crate cap the answer is `unverified`, not skipped.
- Stage: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H351/stage

## Compile proof of H287/stage-1 plugin workspaces (live)
37 plugin workspaces hold the 46 files (list: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H351/gen/workspaces.txt, runner gen/run.sh, one workspace at a time at nice 10, `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --manifest-path <ws>/Cargo.toml`). After waiting for the memory broker (~25 min queue behind the fleet) workspace 1 (✒️writer) compiled 715 crates with 0 `error` lines and was still running when stopped; workspaces 2-37 were not run (each is hundreds of crates; hours on this host). No red observed, but only 1 of 37 is evidenced. Resume: run gen/run.sh again (done.N markers skip finished ones).

## Rev 2
- Policy roots of the Rust ownership graph are now the whole checkout (`roots: [""]`, excluded segments extended with .🧬semio bazel-out dist tmp temp test-results). New fixture case: a crate under `libs/outer` (outside the four roots) is selected; fails with the old roots, passes now. The original land test (crate under crates/a) works unchanged again, so that test edit was dropped from the stage.
- Offload: `gen/offload.ts` ships each workspace's touched crates (cargo gate, no-op overlay entry) through `offloadCheckoutTestV1` as the land Rust gate does, 3 at a time. Refused: no-endpoint (needs SEMIO_WORKSPACE_ROOT), then no-idle-machine (1 of 16 workers compatible, free memory below 3072 MB) and queue-timeout. Logs gen/offload-*.txt.
- Local fallback `gen/run2.sh` (nice 10, one workspace at a time, `-p` touched crates): workspace 1 reached 787 crates, 0 errors, unfinished; 36 not run. No red anywhere. The first local attempt hit a repo-side "Bounded runtime entry image" internal error (not Rust), a rerun did not.
