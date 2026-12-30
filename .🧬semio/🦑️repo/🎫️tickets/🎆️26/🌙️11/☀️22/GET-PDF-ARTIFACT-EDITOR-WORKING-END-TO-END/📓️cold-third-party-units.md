# 📓 Why the pdf-1-7 editor lane recompiles proc-macro2, quote, unicode-ident, zmij

Read-only investigation. No build, lane or source was touched.

## Evidence

1. **Feature sets are equal.** Old and new `lib-proc_macro2` fingerprints both carry `features ["default","proc-macro"]`, and `zmij`/`unicode-ident` carry `[]`. `serde_json` features match too. Feature unification (`selected`, set by `wasm-slim.sh` and by the native-build policy `featureUnification: "selected"`) is not the cause.
2. **Versions are equal to HEAD.** `🌎️hub/Cargo.lock` differs from HEAD by 23 package entries, all workspace members (for example `semio-hub-stdio-pdf-1-7-editor-prototype-component`, `semio-s-artifact-note-*`). proc-macro2 1.0.106, quote 1.0.45, unicode-ident 1.0.24, zmij 1.0.21, serde_json 1.0.149 are unchanged. The 22:49 lock change does not touch these units.
3. **Profile, config, path and compile kind are equal.** Cold and warm units share `profile` 974145, `config` 8914, `path`, `compile_kind` 0. Only `rustflags` differs.
4. **The cold units differ only by `rustflags`.**
   - warm `lib-proc_macro2` 58273fb50d1dbb66: profile 974145, rustflags `["-Z","threads=0"]`
   - new `lib-proc_macro2` fb01c107966a88c7: profile 974145, rustflags `[]`
   - warm build-script 6ce47b5e978e2875 has threads=0, new build-script 9dd18ba91312e2da has `[]`
   - the same pattern hits quote (`19894…` threads=0 vs `e26d…` `[]`), serde_json (`53bef…` vs `3db9…`, `764d…`, `7583…`) and zmij (`5d51…` vs `4d5e…`, `10b9…`).
5. **Both variants already exist in old lanes.** `note-lane-keep` holds quote `859785…` with `[]` and `ea3739…` with threads=0 at the same profile. So the `[]` variant is not new; it is selected by some invocations and not others.
6. **Build dir and target dir differ, but do not enter the hashes.** The running cargo has `CARGO_BUILD_BUILD_DIR=…/u/l/p17ed1` and `CARGO_TARGET_DIR=…/p17ed1/t-ce555540`; the note lane used `p1a359`. Fingerprint `path` values are identical.
7. **Env of the running cargo** has no `RUSTFLAGS` or `CARGO_ENCODED_RUSTFLAGS`, so `[build] rustflags` from `.cargo/config.toml` should apply. The running process did not show why the new units recorded `[]`.

## Cause

The cold units are the variant of the same unit recorded with `rustflags []` instead of `["-Z","threads=0"]`. Cargo's unit hash includes rustflags, so each variant is a separate unit. The new run selected the `[]` variant for the leaf units (proc-macro2, unicode-ident, zmij, quote, serde_json) and everything above them inherited new hashes. The exact code path that drops `-Z threads=0` for host and some target units was not found; `unitThreadsVerdictV1` appends `-Z threads=N` in the rustc wrapper only, so it does not explain a cargo-recorded `[]`. Not verified.

## Later rebuilds

- Source edits in workspace path crates do not change third-party unit hashes. Those units stay warm if the flags variant matches the one already on disk.
- The lane now holds both variants of every third-party unit listed above, including the new `[]` ones. A later build in this lane that selects either variant should hit warm entries.
- Caveat: the variant flipped between invocations in the past, so a rebuild can still go cold if the flag selection differs. Verify with the `fingerprint/*.json` rustflags field after the next run.

## Not checked

- Whether `wasm-slim.sh` and `🔒️wasm-note-held.sh` diverge in any env var beyond the feature unification line (the note script reads the policy value, which is `selected`).
- Whether the running build has finished writing fingerprints for every unit.
