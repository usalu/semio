# Lane WIN: g1-m05 rustup.exe "Access is denied"

## Cause
- `🔵️.ps1:436` is only the throw in `Invoke-RustupCommandUnderLock`; the failure is rustup-init's own: `could not remove 'rustup-bin' file: ...\.cargo\bin\rustup.exe: Access is denied (os error 5)`.
- `Ensure-RustupUnderLock` re-runs the pinned rustup-init (1.29.0) over an existing rustup whose version differs (existing settings.toml shown in the log). On Windows, `cargo.exe`/`rustc.exe`/`rustfmt.exe` in `.cargo\bin` are hardlinks of `rustup.exe`; rustup-init must delete them, and cannot while any such proxy runs (a cargo/rustc/rust-analyzer from a previous attempt or a fleet build, or an AV scan). Every retry hit the same lock, so the native stage never completed. Not verified on the host (no Windows access): the holder identity is inferred from the error and the install layout.

## Done
- `🔵️.ps1`: new `Get-RustupBinaryHolders` (processes whose image lives in the cargo bin dir). `Ensure-RustupUnderLock` now (a) keeps a working older rustup and logs a typed en/de notice naming the holder processes instead of attempting the replacement; (b) if the replacement still fails and a working rustup exists, keeps it with an en/de notice; (c) with no rustup installed, fails as before.
- `🐚️.sh`: same semantics for macOS/Linux: a failed rustup-init over a working rustup is kept with the same en/de notice; download/verification failure and the no-rustup case still fail hard.
- Tests: `🧪️tests/🧰️toolchain/🟦️.ts` new test "a failed rustup replacement keeps a working installed rustup and fails when none is installed", rows `rustupReplacementFailureRows` in `🧪️tests/🧰️toolchain/🔣️.json`. Existing version-decision tests untouched.

## Verified-by
- `bash -n` on the shell script. `bun test -t rustup` on the toolchain test file: 4 pass (the 3 version/Windows-text tests plus the new one). The one `repo test-file` run of the full file failed only on the new test before a test-name collision (installer path vs RUSTUP_HOME) was fixed; it was not re-run through `repo` afterwards.
- pwsh is not installed on this host; the PowerShell change is written, not run.

## Not done
- No Windows run; the fleet worker needs the replica to deliver the change. Holder detection is by image path only, it does not kill anything.
