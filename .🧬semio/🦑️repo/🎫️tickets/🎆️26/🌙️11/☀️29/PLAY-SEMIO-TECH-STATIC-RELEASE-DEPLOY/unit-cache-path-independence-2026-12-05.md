# Unit cache and the build root (2026-12-05)

## Question
Did moving the Cargo build roots from `<checkout>/.cache/s/<id>` to `~/.l/3f08/c/<id>` (`🏠️short-base`) cause the near-zero reuse (810 compiled, 1 reused; earlier attempt 3935 compiled, 1751 reused: 880 local, 871 fleet)?

## Answer: no. Keys are already path-independent by construction
- Key inputs are tokenised before hashing: `portableRootsV1` / `portableTextV1` (`🛰️fleet/🪪️identity`) replace cwd, workspace, Cargo home, rustup home and sysroot by tokens; `machineNeutralRemapV1` and `normalizeRustcArgumentsV1` (`🔏️key`, `🧭️remap`) reduce remap `FROM`s, `-L`, extern and out paths to roles (`@@semio-cwd@@`, `⟨cargo-build-dir⟩`, `⟨cargo-registry-src⟩`, `⟨rust-src⟩`); `canonicalWorkspaceArgumentsV1` and `canonicalOutDirectoryArgumentsV1` remap the compiler frame to `/semio/workspace` and `/cargo/out-dir`; the key never contains the lane root.
- The only path dependence is intended: a unit whose output bytes contain a real path (`leakedRootKindsV1`) is keyed on those real paths (`localKeyV1`/`remoteKeyV1` with `sensitive`). Measured in the machine lookup log (`.cache/b/r/m/u/y/lookups*.jsonl`, 3645 rows since 16:58): 3546 rows have the empty-root component; of the 1302 release-profile lookups since 17:29 only 39 (3 %) are root-sensitive (`libc`, `tokio`, `build_script_build`, `wgpu`, ... i.e. `env!(CARGO_MANIFEST_DIR)`/panic-path users). Their key changes with the snapshot id (content digest), not with the new base.
- Logged `args.remap` texts of all release lookups contain no absolute path (`@@semio-cwd@@=.`, `⟨cargo-registry-src⟩=`, `⟨rust-src⟩=/rustc/<commit>`).
- Existing test `🧪️tests/📸️snapshot-roots/🟦️.ts` already asserts equal keys across two snapshots under `.l/3f08/c/<id>` and the live tree, and that only a changed crate and its consumers get new keys (plus a real-rustc restore across snapshots).
- Key code (`🔏️key`, `🧭️remap`, `🛰️fleet`) was not modified since before 12:50; only `📜️script.ts` (17:13: `frameRootV1` workspace frame, `roots` passed to lookup/restore/publish, entry miss reasons) and the snapshot protocol changed.

## What the data does show
- 1226 of 1302 release lookups since 17:29 were `miss` with reason `absent` (no local entry, fleet had none for the key). Hits: 53 local, 23 fleet.
- All 624 wasm32 lookups (133 registry crates, 491 workspace crates) missed; host registry release units hit 46 of 320. Registry wasm crates (e.g. `adler2`) depend on no workspace content, so their miss means the key inputs or the fleet content differ from the earlier attempt (target/profile `-C opt-level=s lto=off codegen-units=16 strip=symbols`, `getrandom_backend` cfg, toolchain `host-independent:` identity), not the root.
- The lane logs hold 94 `miss ... nearest ... differs in` explanations (`.cache/b/r/m/u/l/*/`): 80 differ in `extern:*` only (cascade of a changed upstream crate, mostly `semio_framework_value_control_contract`), 13 in `args.remap,args.source,env:⟨recorded-name⟩,extern:*` (workspace frame vs package frame, the `frameRootV1` change at 17:13), 1 in `platform,toolchain`. None names a root or path component.
- The lookup log starts at 16:58 (rotation), so keys of the earlier attempt cannot be diffed directly. Cause classes in order of evidence: (1) content cascade through `extern:` digests after new members and a changed leaf-most crate, (2) the 17:13 frame change (`frameRootV1`) re-keying workspace crates, (3) wasm profile/toolchain inputs for the all-miss wasm units. To settle (3): run the release once with `SEMIO_UNIT_CACHE_TRACE_KEYS=1` for `adler2` wasm and diff against `repo cargo`-built keys of the previous attempt, or ask the fleet `slotKeys` for the `adler2` wasm slot.

## Change
- Added regression test "the build root is no key input" to `🧪️tests/📸️snapshot-roots/🟦️.ts`: one fixture set of crates keyed under the new short base, the retired `.cache/s` layout, another machine's home, a path with a space and `/tmp`, each equal to the live-tree keys. No source change was needed.
- Not verified: `repo test-file` for that file fails to start at 19:0x because another agent's in-progress edit removed the export `requireAdmissionSchemaAtManifestV1` from `native-build/🎟️admission/🟦️.ts`. Re-run when that is repaired.

## Open (not fixed, by design)
The 3 % root-sensitive units cannot be made path-independent without changing the bytes the compiler bakes (`env!("CARGO_MANIFEST_DIR")`); a fixed virtual root would need the snapshot id out of the path (stable per-checkout build root), which would trade away the content-addressed snapshot isolation. Not done.
