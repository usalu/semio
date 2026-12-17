# Raster Editor Crate Split (2026-12-14)

## Cause

`semio-s-artifact-raster-raster-editor` is gated by the source boundary of 32 files and 262144 bytes (256 KiB) per crate. The rule lives in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts`. It is a deliberate law and was not changed. The editor's `#[path]` closure had grown to 45 files and 417,579 bytes. APNG refusal, clipboard paste and paint-stroke notices, and PNG import progress tipped it over. The `fragment` read refusal was only the remaining read budget after the total ran out.

## Split

Only app-independent seams could move. Every module that names `RasterPlayApp` (app, export, reserved-import, retained-commands, copy and paste) cannot sit below the app without making it generic. The orphan rule keeps `RasterPlayApp` in the top crate.

New sibling crates, each at `<domain>/📦️packages/🦀️rust` with `[lib] path = "../../🦀️.rs"`, so no source file was moved:

- `semio-s-artifact-raster-raster-editor-clipboard` (`📋️clipboard`). Everything except copy and paste: 21 files, 126,684 bytes.
- `semio-s-artifact-raster-raster-editor-store-preparation` (`📬️store-preparation`). 2 files, 38,017 bytes.
- `semio-s-artifact-raster-raster-editor-action-bridge` (`🔁️action-bridge`). 1 file, 9,091 bytes.

Remaining editor crate: 21 files, 243,242 bytes (limit 262,144, about 7% headroom). The next candidates are copy and paste (about 37 KB), which need to be made generic over the editor, and the media export (about 49 KB).

Changes needed to cut the cycles:
- Clipboard modules are now `pub mod`, and `pub(super)` became `pub`.
- `png_input_length` and `decoded_base64_length` moved from paste into `system_png`, along with their test.
- `wire::mounted_png_ceiling` and `CopyImageWork::new` take the owner release share as a parameter. The editor passes `raster_mounted_owner_policy().turn_release_share()`.
- `RASTER_RETAINED_WORK_ITEMS` moved from retained-commands into the store-preparation crate. The editor root imports it.
- The copy and paste modules are mounted at the editor root as `clipboard_copy` and `clipboard_paste`.

## Files changed

- Raster nested workspace `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`: 3 members and 3 workspace dependencies.
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/📦️packages/🦀️rust/📜️script.ts`: package list.
- Editor `📦️packages/🦀️rust/Cargo.toml`: 3 new dependencies.
- Editor sources: `🦀️.rs`, `🖥️app/🦀️.rs`, `🌱️initialization/🦀️.rs`, `🧵️retained-commands/🦀️.rs`.
- Moved-domain sources: clipboard `🦀️.rs`, `📏️wire`, `🖼️system-png`, `📌️paste`, `✂️copy`; `📬️store-preparation/🦀️.rs`; `🔁️action-bridge/🦀️.rs`.
- Three new `Cargo.toml` files, one per new crate.
- `📋️build-owners.json`: synced with `repo ./📜️script.ts verify build-owners sync`, which added 3 entries.

## Build results

`repo cargo ... check --workspace` on the raster workspace:
- All new crates and the editor crate compile. Only warnings remain, and none are new errors.
- The top crate `semio-s-artifact-raster-raster` was refused for memory (needs 7834 MB, exit 3 "NOT RUN (capacity)"). It is not a compile error, so it needs a retry on a calmer host.
- Logs are in `🗑️generated/editor-split-check-{1..4}.log`.
- Runs 1 and 2 were my own timeout and the missing dependency errors, which were fixed.

Nx task `semio-hub-raster-component:component:prototype` (68 min):
- The component driver passed the source boundary (0 `boundary-exceeded` hits). It reported "1081 unit(s), 1 component(s) staged, 0 failure(s)" and "semio:raster: built, described and materialized" (report `.cache/b/r/m/components/runs/w6F4MGT/r/report.md`).
- The Nx task then exited 1 with `Unauthorized: Unauthorized`. This came after the successful component build, during the `build:implementation-source` and `nx:fixed-cache` steps. It is unrelated to the crate boundary and needs separate follow-up.
- Log: `🗑️generated/nx-component-prototype.log`.
