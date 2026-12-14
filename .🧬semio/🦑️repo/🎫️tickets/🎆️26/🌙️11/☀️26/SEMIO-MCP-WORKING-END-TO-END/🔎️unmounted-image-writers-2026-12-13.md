# Writers into the unmounted Rust image mount point (2026-12-13)

## Stray content (`.cache/b/r-stray-2214`, `r-stray-2220`)
`u/` (unit cache: ballast, fill/retention journals, lanes), `timing/cargo-phases.jsonl` (phase ledger of `repo cargo`), `profile-guard.json` (profile digest), `cargo/home` (CARGO_HOME),
`build-telemetry/` (unit telemetry of the Cargo broker). All are written by the native `repo cargo` / `repo test-rust` launch (`session::Launch::begin`, `Ledger::open`, `Scratch::born`, lane placement),
which hard-coded `<root>/.cache/b/r/m` and wrote before anything made sure the image was attached. Even the old installed binary re-created the stray on every launch while `r` was empty.

## Why every later start refused
The creator of the image (TypeScript compiler store, `withRepositoryCompilerStoreOwnedV1` -> `openRepositoryCachePartitionV1`) runs after the native launch; it found a non-empty mount directory
(`storage.native-receiver-has-neither-fixed-dmg-nor`). With an empty `r` the same image was created and attached without error (22:23, `disk15s1` on `.cache/b/r/m`), so the stray writes, not the image creation, were the blocker.

## Fixes
1. Rust gate `session::store::require(root)` (`🛤️session/🔌️store/🦀️.rs`), called by `repo cargo` (`🦀️cargo/🦀️.rs run`) and `repo test-rust` (`🎚️test/🦀️.rs run`) before `Launch::begin`:
   mounted (st_dev of `m` differs from `r`) or plain `fixed.dir` -> proceeds; detached image with an empty `m` -> attaches (bounded, StorageKit-aware primitive `native-image-attach`) and verifies the mount;
   `m` with entries -> refuses naming them; image absent -> refuses naming `repo run repo-cache-reset:cache-reset-rust` (the creator). Nothing is written in any refusal. Texts bilingual in `🛤️native/🧬️schema/🔣️.json`.
   The duplicate `STORE` constant of `🦀️cargo/🦀️.rs` is gone (uses `session::STORE`).
2. TS gate `requireMachineImageMountedBelowV1` (`machinePathV1`): on darwin a bare existing mount directory below a partition without `fixed.dmg`/`fixed.dir` is refused (`image-not-mounted`); before it returned silently, the hole the writers fell through.
3. `exact()` of the Native cleanup command now throws `Exact created Native physical identity required: {path, directory, expected:{dev,ino,size}, found:{symbolicLink,directory,file,dev,ino,nlink,size}}` (or `found:"absent"` with the errno), via exported `nativeIdentityMismatchV1`.

## Open point (cause of the 21:38 `exact()` failure)
The original log carries no path (fault log `ff4d52c7` is gone), so the cause is not proven. Most likely the reset removed and re-created `r`/`m` while a captured parent identity (`scope.parents`) was still held, so dev/ino changed
mid-scope. The next occurrence names the path and the differing field.

## Tests
- `🧪️tests/🚧️bare-mount` (TS, vectors incl. darwin refusal of a bare mount point without image) - pass.
- `🧪️tests/🪪️identity/🟦️.ts` (TS) - pass.
- Rust `store::tests` (3 tests: pass-through, absent image/bare mount refused untouched, attach once/verify/stray refused) in `🔌️store/🦀️.rs`.

## Not covered
`🔍️discovery/🧾️schema-scope-catalog/🧰️schema-commands/🦀️.rs` writes `.cache/b/r/reports` directly below the partition (not `m`); unchanged.
