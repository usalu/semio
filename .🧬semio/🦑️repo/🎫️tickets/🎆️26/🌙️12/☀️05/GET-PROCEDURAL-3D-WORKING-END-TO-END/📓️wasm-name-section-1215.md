# Wasm guest name section (2026-12-15)

Cause: the consumed Cargo profile rendered `strip="symbols"` for every wasm32-wasip2 component, even in mode prototype. rustc maps `symbols` to `--strip-all`, which drops the wasm `name` section.

## Files changed (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/`)
- `🟦️.ts`: `renderCargoProfileConfigurationV1` and `verifyCargoProfileConfigurationV1` now strip by `plan.profile==="prototype"?"none":(browser|component)?"symbols":"debuginfo"`.
- `🧪️tests/📥️consumption/🔣️.json`: 5 prototype wasm fixtures flip `strip` from `symbols` to `none`.
- `🧪️tests/🔣️wasm-name-section.json` (new fixture) and a new law in `🧪️tests/🟦️.ts`: prototype component, lean component and wasip2 artifact render `strip=none, debug=0` (no DWARF); release component stays `symbols`; the verifier rejects a flipped strip.

## Before and after (prototype component, selectors)
Before: `profile.prototype.debug=0`, `profile.prototype.strip="symbols"`.
After: `profile.prototype.debug=0`, `profile.prototype.strip="none"`. `opt-level="s"`, `lto="thin"`, `codegen-units=16`, `debug-assertions=false` and `trim-paths="object"` are unchanged. Release is unchanged: `strip="symbols"`.

## Tests (`repo test-file`)
- `🧪️tests/🟦️.ts`: 25 pass, 0 fail, including the new law.
- `🧪️tests/📥️consumption/🟦️.ts`: 27 pass, 1 fail. The failure, "isolated bridges retire redundant profile declarations", is a missing `🎛️dashboard/🧪️tests/🧭️journeys/📦️packages/🦀️rust/Cargo.toml`, unrelated to this change.

## Not verified
- I did not run a wasm build.
- I did not trace the pipeline after `cargo` for `wasm-opt`, `wasm-tools strip` or jco transpile. `wasm-opt` appears only as a workspace dependency in `⚡️caching/📋️project.json`, and a quick grep found no component stage that strips. Confirm after the rebuild that `wasm-tools objdump` shows a `name` section.
- The `[profile.*]` cache keys change, so the guests rebuild.

## 🩹️ Correction (15:30): `strip="debuginfo"`, not `"none"`

The first rebuild with `strip="none"` failed: the linked flow component was 723,658,898 bytes and `semio-plugin-describe` rejected it (`component size 723658898 exceeds limit 536870912`). `debug=0` only stops *our* crates from emitting DWARF; the prebuilt `std` rlibs still carry debug info, and `strip="none"` keeps it. `strip="debuginfo"` makes wasm-ld run `--strip-debug`, which drops every DWARF section and keeps the `name` section. Prototype renders and verifies `debuginfo` now; the law fixture, the test and the five consumption fixtures follow. The release components stay at `symbols`.

## ⏪️ Reverted (16:05): prototype guests stay at `strip="symbols"`

`strip="debuginfo"` still linked a 720,914,452-byte flow component, so the size is not DWARF. Without `--strip-all`, the linked core keeps something of roughly 200 MB that `symbols` removes; the name section alone cannot be that large. The renderer, verifier and consumption fixtures are back to `symbols` for every wasm guest, and the name-section law and its fixture were removed.

**Follow-up (open):** symbolized guest profiles need a post-link step that keeps only the `name` section, for example `wasm-tools strip --all --keep-section name`, applied after describe. Alternatively, measure which custom section grows with `wasm-tools objdump` on a `strip="none"` link. In the meantime, symbolize profiles offline with a `strip="none"` local build of one guest, outside the 512 MiB activation path.
