# Lane UCF Result (12/11 Midday): g1-m07 unowned Cargo flag, g1-m17 rust-objcopy SIGABRT

## Done
- m07 (and m08, same fault 12/10 15:29 and 16:45): cause was `-Z share-generics=yes` (added to `.cargo/config.toml` on 12/10) not owned by the compiler-flag admission (`Protocol.unstable`), so `readCargoCompilerConfigurationV1` threw the bare "Unowned Cargo compiler configuration flag". The schema ownership (`share-generics=yes`) and the typed en/de `UnownedCargoCompilerFlagErrorV1` (flag + owner + path) were authored by peers (CFG/IN2) but the working-tree `admission/🟦️.ts` had been reverted by the stale write at 15:01 (bare `Error`, test imports of the typed error would fail). Restored the file from HEAD (only that hunk differed). The current `.cargo/config.toml` and `~/.cargo/config.toml` both pass admission (probed, 4 and 1 sources).
- m17: not disk exhaustion. Log: dyld "Library not loaded: @rpath/libLLVM.dylib" for `rust-objcopy` (needs `rustlib/<host>/lib/libLLVM.dylib`; present on g1-server) -> the llvm-tools component on m17 lost its library (swept; rustup still says "up to date"). rustc runs rust-objcopy for the seed's `-Cstrip=symbols`, hence SIGABRT as a warning only (seed still built). The 40 failed runs/warden cancellations are separate memory/disk pressure, not objcopy. The strip setting is fine.
- Fix: `repair_rustup_llvm_tools` in `🔩️native/🥾️bootstrap/🐚️.sh`, called after the toolchain install: runs `rust-objcopy --version`, on failure removes/re-adds `llvm-tools`.

## Verified-by
- `repo test-file` admission test: 3 pass. `bash -n` on the bootstrap script: ok.
- Not run: the bootstrap repair on a broken toolchain (no access to m17).

## Not done
- m07 cannot be confirmed fixed until it syncs and retries (offline 22 h, its record predates the schema edit). If it still fails, the new typed message will now name the flag.
