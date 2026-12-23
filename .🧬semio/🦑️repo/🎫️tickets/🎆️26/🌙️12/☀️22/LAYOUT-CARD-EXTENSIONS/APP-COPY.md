# Layout playground from a standalone copy

## State (2026-12-23)
The copy is made, but **the app does not run yet**. The first start stops at `repo dependencies ensure`:
the copy needs its own `dependencies` cache image, and that needs 27890 MiB free. The disk had about 13 GiB free.
No component was built, so nothing is proven about the component.

To finish: free the disk to about 30 GiB (more is safer, the wasm build comes after), then start `layout-react-copy`.
The largest known candidate is `scratchpad/frozen/.cache` (35 GB of native build output of the other agents).

## Make and refresh
- `sh make-app.sh` creates `/private/tmp/claude-501/s/133567992844/scratchpad/app` (APFS clones; `APP`, `FROZEN` override).
- `sh make-app.sh refresh` syncs the live Layout sources into the copy. Run it before a start.
- The copy lives in a scratch folder. A reboot or cleanup can remove it; make it again with `make-app.sh`.

## Start
- Launch entry `layout-react-copy` in `.claude/launch.json` (port 6079), which runs `serve-app.sh`.
- `sh trial-app.sh` runs the same with the log in `🗑️generated/app-copy.log` and stops below 10 GiB free (`FLOOR`).

## What differs from live
- `🧰️framework`, `✏️s` (without Layout), `.cargo`, `Cargo.*`, rust settings, `📋️build-owners.json`, `📋️project.json`: the 01:32 snapshot
  (`✏️s` stdio drawing as the other agents last synced it).
- `✏️s/🔌️plugins/📏️layout`: live, as of the last refresh.
- Other root files and folders, `.🧬semio` without tickets and caches: live.
- Carried over from live: the `mode` parameter fix in `component-stage/🟦️.ts` and `driver-stages/📸️plan/🧭️closure/🟦️.ts`.
- No `node_modules`, `target`, `.cache`, or links into the live tree. Its own empty git repository (no commits).
- `serve-app.sh` clears `SEMIO_*`, `NX_*`, `CARGO_*`, roots everything in the copy and switches off the owner pool; fleet fetch, remote unit cache and offload stay on, since one compile needs about 4 GB.
- `SEMIO_DEV_STALE_COMPONENT_POLICY` is not set (default `refuse`), so an old component is rebuilt, not served.
  The entry `layout-react` sets `serve`.
- Shared with the machine on purpose: the capacity queue and lease registry under `~/Library/Caches/semio`, and the installed `repo`.

## Not verified
- Dependency install, component build, renderer build, serving, and whether live Layout compiles against the 01:32 framework today.
- Isolation was seen only up to the dependency step (the log names no live path).

## Check after the first successful start
The layout component descriptor under the copy's `.cache` must list the card kinds image, model, text, vector and shape,
and must be newer than the start.

## Problems found
- A second checkout on the same Mac needs about 28 GiB free only to create its dependency image, although the installed
  `node_modules` is 1.6 GB. Not changed: the check protects the disk.

## Refreshed from live, 2026-12-23 04:29

All files the live code refers to had arrived, so framework, `✏️s`, hub, `.cargo` and the root files were synced from the live tree. The stand-in for the file-routing module was replaced by the real one. Nothing in the copy differs from live on purpose any more.

## 🧠 Memory (23 Dec, 08:25)
- `dev playground` takes one 4096 MB grant for its whole life. Recorded peaks of `dev-playground-layout`: up to 4118 MB, so the size is real.
- Best free headroom seen in 30 minutes on this 16 GB Mac: 1832 MB. Holders: replica daemon (1.8 to 4.2 GB), five idle mcp servers (1024 MB reserved each), 3276 MB floor.
- The emitter cannot be prebuilt here: `repo run` passes 256 path characters in this copy, and its script accepts only the invocation of the repo runner.
- A waiting playground blocks smaller requests behind it. Start it only when `repo capacity status --json --summary` shows 4096 MB headroom.

## 🧊 Frozen clone, 23 Dec 10:45
Refreshed from live at 10:10. Exception: the Draw plugin is the state of 01:32, because live declares `🖊️pen-session/🦀️.rs` without the file (blocker g1-m20-427). Replace it once the file arrives.

## 🔄 App copy, 23 Dec 11:55
The framework is the live state of 04:29. Draw and Forms are the state of 01:32 here and in the clone, since later ones miss files or methods. Newer from live: the Layout plugin, its hub composition, the renderer folders `📐️Canvas2dHost` and `🎞️Scenes` (fixed marker) and the original-read access fix. Do not sync everything again before Draw's `🖊️pen-session` and Forms' `ActionArgDef::hidden` have arrived.

## 🩹 Overlay, 23 Dec 13:48
Live `🧬️schema/📸️snapshot/🦀️.rs` derives `DslOwnedReceiving` since 13:42, but the nested types do not have it yet (another worker). `scratchpad/frozen.overlay` holds that file without the derive and the `receiving` module; `layout-cargo.sh` lays it over the clone only.

## 🧊 Frozen clone, 23 Dec 15:40
A refresh at 15:08 took a half-delivered live wave (about 60 missing modules in brep, flow and procedural, plus the crate `original-actor-context`). Restored to the state before: framework 10:10, Draw and Forms 01:32, Layout live with the overlay. Final test results count for that state, not for live. Before the next refresh run `mods.py` and `crates.py` and sync only when both are clean.
- 15:50: overlay also holds Layout's `🚪️io/📤️export/📐️vector-scene/🦀️.rs` without `paint: None`; that field belongs to the newer Draw.

## 🧠 Git scans of the Claude app (23 Dec, 19:00)
The desktop app runs `git diff --numstat -M --raw <base>` and `git ls-files --others` for the open session; on this repository each diff grows to 2.7 to 3.4 GB. No setting or open pane controls it. It seems to follow session activity, so use one long background job with one result instead of many short turns while a build waits for memory.
