# SQLite Final Link Recovery

The active cargo 87812 → rustc 55608 → MSVC link 38700 chain was verified by process parent and creation time. The live response is UTF-16LE and has 332 arguments. The linker uses the nightly-2026-07-20 x86_64 MSVC toolchain.

A snapshot is prepared under `🗑️generated/sqlite-link`: the 12 final-unit object inputs were copied byte-for-byte, with SHA-256 digests in `manifest.json`; all original dependency archive paths existed at snapshot time. `link.rsp` retains the 332 arguments in order, changing only the 12 object paths and `/OUT`, and adds an isolated `/PDB` plus explicit local MSVC and Windows SDK library paths. The original response SHA-256 is recorded. No Cargo settings or live build files were changed.

The toolchain contains `C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe`; `-flavor link --version` reports LLD 22.1.8. The recovery link has NOT been run, and equivalent behavior is not established; MSVC LINK and LLD may differ, and the original linker environment has not been captured. Archives and libraries remain referenced in place and may change or disappear. This is a separate link, not a Cargo-produced artifact or proof of Cargo success.

If needed, from the repository root, run the following after confirming the snapshot and dependency files remain intact:

```powershell
repo tools exec --light bun -- -e 'const p=Bun.spawnSync(["C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/lib/rustlib/x86_64-pc-windows-msvc/bin/rust-lld.exe","-flavor","link","@C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated/sqlite-link/link.rsp"],{stdin:"ignore",stdout:"inherit",stderr:"inherit"});process.exit(p.exitCode??1)'
```

If linking succeeds, run the same Cargo test name filter on the isolated Rust test harness (Cargo did not use `--exact`):

```powershell
repo tools exec --light bun -- -e 'const p=Bun.spawnSync(["C:/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated/sqlite-link/sqlite-test.exe","sqlite_stage_is_connection_local_and_does_not_survive_reopen"],{stdin:"ignore",stdout:"inherit",stderr:"inherit"});process.exit(p.exitCode??1)'
```

A passing isolated harness establishes its test result only; retain the normal Cargo result separately. Remove the generated directory when the ticket is finished.

The isolated LLVM link succeeded and produced a 15,312,896-byte native test executable from the 332-argument MSVC capture. Eight of nine tests passed. The ordinary MSVC build independently finished and passed the targeted staging test. The full isolated run found the child-path bug documented in the SQLite staging report. The live build was never modified. The next canonical full suite and a read-only argfile capture are active. [Isolated runner](run-sqlite-isolated-link.mjs) [Staging and child dispatch](sqlite-staging-integrity-2026-12-04.md)

The normal linker process was created at 18:13:36 UTC and the ordinary test log finished at 18:27:24 UTC. The separate LLVM runner log was created at 18:27:36 UTC, the isolated executable at 18:27:43 UTC, and its suite log finished at 18:27:48 UTC. These wall-clock markers include different work in the two runs. For a toolchain decision, benchmark both linkers on the same captured final unit, measure peak memory and debug symbol behavior, and use the normal Windows Cargo lane for the parity gate. The experiment is evidence for an investigation, with the managed linker policy unchanged.
