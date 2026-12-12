# Lane IN7: repo-mcp:install flights 55-56 (wave 12/11-12, 00:51-01:58)

## Done
- Step 0: `repo cargo check` of repo-cli, replica-engine, replica-daemon, dsl-record-model, dsl-record-receiving-owned: exit 0 (01:00).
- Step 1: `SEMIO_REPO_SEAL=promote repo tools list` sealed e24d9cbe171b.
- Step 2: boundary sweep (BND measure script, `🗑️generated/in7/measure.ts`, all 8516 manifests incl. non-workspace): over limit only outside the install closure (artifact-stdio-* generated crates, pdf-next-scaffold, semio-hub, semio-framework-core/pack by lines); install closure crates all under; >=99.5%: io-base64 (own 32 KiB limit, 100%), flow-host-session, brep-engine, host-guest-runtime.
- WNB TS typecheck (`🔁️replica/🟦️.ts`, `🥾️entry/🟨️.mjs`, `📥️installation/🟦️.ts`): found TS2367 at `🔁️replica/🟦️.ts` loadSlot (redundant `mode!=="ignore"` inside an already narrowed branch); removed it, typecheck passed.
- Flight 55 (01:10-01:17) FAILED: `Transient or unowned Rust compiler environment refused: SEMIO_NATIVE_SOURCE_DIGEST` (WNB's `option_env!` in `🔁️replica/🔄️native/🦀️.rs` is not an owned compiler environment name). Fixed cleanly: `build.rs` writes `native-digest.txt` into OUT_DIR (digest from the env input or the release-profile native_digest, else empty) and `embedded_digest()` reads it via `include_str!(concat!(env!("OUT_DIR"), ...))` (OUT_DIR is an owned name). `cargo check -p semio-framework-replica-native --lib` exit 0.
- Flight 56 (01:19-01:57) LANDED: generation 3a1054a5ee6f (release build took ~35 min under fleet load); graph service running. Carries everything posted before ~00:50 incl. NAT/WNB/SEA/CP2/CP3/FMA/FMB/VCS/NEW/BND/SUP/RET/WK2/WKR.
- WNB verified: `/Users/Shared/semio-store/v1/native/darwin-aarch64/001797037002910-882bce17ff9ab624/native.json` exists (sha 882bce17ff9a, 70.7 MB, sourceDigest bea252ed7e7e, generation 3a1054a5ee6f, publisher g1-server). The install staged the binary itself into `entry/native/repo` (01:56): `repo.digest` = bea252ed... = the SOURCE digest (not the binary sha); entry bootVersion 24; the daemon restarted by itself (pid 81940, 01:57:29, no directed restart needed); `attest.json` `code` and `daemonDigest` = bea252ed7e7e (was 34fd9c74ba8a), so the attester now sees the worktree source digest.
- Step 4: `bun nat-publish-code.ts --pin`: code snapshot b812b6fcf12b sealed, self-check ok, published, `event-pins.json` pin 1 = b812b6fc... (was 89d323c5).
- `repo fleet status` 01:58: 0 ready, 1 working (m11), 8 silent, 9 offline, 1 without record; worker faults unchanged (no worker has booted into the new code yet; they pick the native binary up on their 300 s stage timer once they are alive).

## Not done / caveats
- Test-only break from WNB: `cargo test -p semio-framework-replica-native --lib` fails to compile (`binary` not found in `📤️publication/🧪️tests/🦀️.rs` lines 67-89, 4 errors); lib check is green. WNB owns it.
- Operator-side worker boots (m11/m16/m17) still outstanding (operator-actions-1211.md).
