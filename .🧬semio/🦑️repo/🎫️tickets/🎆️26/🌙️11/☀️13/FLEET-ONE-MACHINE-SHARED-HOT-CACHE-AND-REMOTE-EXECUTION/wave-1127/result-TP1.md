no gap: the real workspace already applies `trim-paths = "object"` to host units and a sysroot remap in the wrapper; "not shared: any other reason" is dominated by `unreadable-source`, not host paths.

# TP1: does the real workspace leak host paths into proc-macro unit keys? (12/04)

## 1. Code facts
- Root `Cargo.toml` and `.cargo/config.toml` carry no `[profile.*] trim-paths` (only `cargo-features = ["trim-paths"]`). The profile is injected as CLI `--config` selectors by `renderCargoProfileConfigurationV1` (`🏗️build/🎚️mode/🦀️profile/🟦️.ts` line 74): `profile.<p>.trim-paths="object"` for every repository and isolated workspace.
- The wrapper (`🗃️unit-cache/📜️script.ts` lines 204-213, `sourceRemapped`) appends `rustSourceRemapArgumentsV1` (`🧭️remap/🟦️.ts` line 71, sysroot `rust-src` to `/rustc/<commit>`) whenever Cargo passed `--remap-path-scope`. Checkout root, OUT_DIR and workspace are canonicalised in the same chain (`canonicalSourceArgumentsV1`, `canonicalOutDirectoryArgumentsV1`, `canonicalWorkspaceArgumentsV1`, `moduleRemapV1`).
- Measured with a scratch workspace on the pinned nightly (proc-macro crate `pm` + user crate, only `profile.dev.trim-paths="object"` and a `build-override.opt-level` selector as the renderer emits): `cargo build -v` gives `--remap-path-scope=object` to the proc-macro unit too (build-override inherits trim-paths). So the guard runs for proc-macros and build scripts in the real flow. UC1's leak needs a manifest with no trim-paths at all (scratch tests, hand-run cargo outside the launcher), which is the only gap and is a test-only one.
- Old dylibs (Oct 13, `~/semio-wave-sp/1201/H488/ov/.../libserde_derive-*.dylib`) do embed `~/.rustup/.../rustlib/src` (112 hits), but they predate the 11-22 guard; I could not find a current-store dylib on disk to re-count.

## 2. What "not shared: any other reason" is
The fleet catalogue names 12 reasons; every other skip file counts as "other". This machine's `.cache/f/unit-counters/skip` (since 12/03): read-only 5053, upload-expired-down 2066, **unreadable-source 593**, upload-expired 551, key-incomplete 260, path-dependent 234, **bypass-no-artifact-messages 173**, **upload-entry-retired 148**, upload-failed 137, upload-entry-gone 127, **publish-interface 89**, module-remap-declined 15, diverged 7, others <=3.
"Other" here is about 1030 units: unreadable-source 58 %, bypass-no-artifact-messages 17 %, upload-entry-retired 14 %, publish-interface 9 %. Host-path-dependent units are the separate `path-dependent` bucket (234, 3 % of skips) and `key-incomplete`.

## 3. Lead
- `unreadable-source` is a catch-all (`📜️script.ts` line 272): ANY exception in the key-building `try` (source digest null, extern digest null for non-`extern ` messages, toolchain identity, `unitSourcesV1` failure) is counted as "unreadable-source", and the event keeps only `unreadable-input` without the message (message kept only for `extern `). Next step: record `(error as Error).message` plus crate in the skip counter or event, then group by crate. Candidates: generated sources under OUT_DIR, sources swept between key build and read, stale stamps.
- `bypass-no-artifact-messages` (build script / `--error-format` without artifact messages) is by design a bypass; `upload-entry-retired` is retention churn.
- 11414 / 24 h fleet-wide cannot be split further without the message; no stage produced (no confirmed fix, no manifest touched).
