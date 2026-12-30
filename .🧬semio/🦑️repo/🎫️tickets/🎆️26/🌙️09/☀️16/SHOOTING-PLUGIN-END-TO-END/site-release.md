# 🌐️ Shooting as a static site for 3d-to-2d.semio-tech.com (2026-12-25)

Target: `~/Documents/3d-to-2d.semio-tech.com`. The user commits and pushes; GitHub Pages serves the files. No server, no hub.

## One round

All commands run from the repository root, `T` is this folder.

| Step | Command | Time |
| --- | --- | --- |
| 1. Build copy | `python3 -I T/site-copy.py` | 5 min, once |
| 2. Bring in Shooting's sources | `python3 -I T/site-copy.py --only="✏️s/🔌️plugins/🎥️shooting"` | seconds |
| 3. Compile, bundle, test | `sh T/site-next.sh <component run>` | 20 to 40 min |
| 4. Publish | `python3 -I T/site-publish.py T/🗑️generated/site ~/Documents/3d-to-2d.semio-tech.com` | seconds |

Only TypeScript changed: `python3 -I T/site-settle.py ~/.rb/shooting` (1 min), then `sh T/site-journey.sh <site folder> <journeys>`.

The first build of all needs hours: the descriptor tool (636 units, one compiler), the transpiler (107), the component (about 1,100, mostly on the fleet) and three browser engines (`site-engines.sh`).

## Why a copy

The live tree receives half-finished changes of other machines at any time. `~/.rb/shooting` is an APFS clone that only changes when a script here changes it.

| Script | Purpose |
| --- | --- |
| `site-stubs.py` | empty manifests for crates nobody has published, so the lock resolves |
| `site-frozen-source.py` | release builds read the copy, not a snapshot below `~/.l`, which was emptied during a build twice |
| `site-pin.py` | puts back the exact Rust inputs of the last build; without it one changed data file recompiles everything |
| `site-typescript.py`, `site-coherent.py`, `site-before.py` | take current TypeScript, leave out changes that arrived in part |
| `site-limits.py` | raises the 4,000 line limit for two crates others let grow |
| `site-unused.py` | leaves out the font pack only the WGPU renderer loads |
| `site-pack.ts` | splits the component into verified parts of 8 MB |
| `crate-root-names.py` | finds names a Shooting crate uses but its root does not pass on |

## Rules learned

- Never run other Cargo builds between component rounds: they take over the warm lane, and the next round starts cold.
- A memory grant of 1,200 MB is admitted at once; 2,200 MB starved for 12 minutes.
- Allow the fleet (no `SEMIO_OFFLOAD=never`): 8 to 9 crates at a time instead of one.
- Type errors about missing properties in `ShellHost` are real crashes when they come from a partly arrived change.
- Test a bundle before publishing it.

## The products volume broke on 2026-12-25

`.cache/b/p` (disk image with the finished components and engines) was mounted but empty from 06:39 on. `diskutil verifyVolume` found zeroed-out blocks in its space manager; the image file had shrunk to 6.3 GB. `repo doctor --fix --dry-run` had no repair and advised to wait. The volume was ejected and the folder set aside as `.cache/b/p-damaged-2026-12-25`; the next build created a new one. Everything in it can be rebuilt. The cause is unknown.

## Escape and clicks in the 3D view

- Escape works in layers: it closes the open tool panel, then puts the tool away, then clears the selection.
- Two clicks less than 50 ms apart count as one. Browser tests need a pause between them.

## A copy that silently kept old files (2026-12-28)

`site-copy.py` skipped a file when live had not changed since the last copy, without looking at the copy. 22 files patched by hand in the copy on 24 December therefore survived every refresh, and two release builds failed on `ToolRunJobSlot` although live was right. The script now compares the copied file too and counts `repaired`. Never patch a file in the copy by hand: put the patch into a script that `site-component.sh` runs.

## Notes from the build of 2026-12-29

- Interface version 28; the copy was refreshed as a whole. TypeScript alone: `python3 -I T/site-typescript.py ~/.rb/shooting`, then `SITE_TEST=<folder> sh T/site-refresh.sh`. It locks, bundles inside a memory reservation (an unreserved bundler gets killed) and clones the result.
- The framework now builds static sites itself, so `site-build-pg.py` is gone from `site-bundle.sh`; the site declares `staticLocalStorage`, otherwise nothing is saved.
- If the last link stays "on the fleet" without progress: `SHOOTING_FLEET=off SHOOTING_BUILD_MEMORY=3400 sh T/site-component.sh release`. It needs about 5 GB free.
- Always compare date and size of `semio_hub_shooting_component.core.wasm` after a build: "all inputs unchanged" was once wrong (`component-product-coverage.md`).
