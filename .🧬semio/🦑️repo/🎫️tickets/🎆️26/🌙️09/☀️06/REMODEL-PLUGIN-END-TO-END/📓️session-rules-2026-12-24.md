# Rules for every session and agent on this ticket (from 2026-12-23 21:00)

Goal: the remodel plugin is production-ready: everything a user expects from software that turns photos or video into meshes, from poor pictures without metadata to captures with camera poses and per-pixel depth; interactive, previewed, fast, robust. `T` is this ticket folder. These rules add to `📓️session-rules-2026-12-23.md`, which stays valid (no git changes, no worktrees, no permission or configuration edits, no `cut-state`, never go around the low-memory guard, do not close the ticket).

## What changed
- The reboot at 20:43 deleted `/private/tmp`. **Keep nothing of value in a scratch folder.** Work in progress lives in `~/.rb/work/<track>/`, changed files under `~/.rb/work/<track>/new/<repo-relative path>`.
- Tracks: `quality`, `inputs`, `tools`, `runtime`. The coordinating session owns the browser component build, `~/.rb/pg`, the live browser journey and the ticket close.

## Testing without touching live
- `SEMIO_TRACK=<track> sh T/🐍️cargo-multi-test.sh "<crate> <crate>" [filter]` syncs live into `~/.rb/rm`, lays your track's files over it, builds under `build.lock` and runs the tests outside it. Remodel files only: framework changes go through `~/.rb/rm` with backup and restore, as before.
- A build queued on the lock waits by itself; start it in the background and go on editing. Batch: one build for many changes. Browser build at the moment: started 20:55, about 70 minutes; no cargo and no headless browser before it ends.
- Land in live only when your tests are green, all files of the change in one step, after a three-way comparison with the live file (others edit too). Then remove them from `new/`.

## Ownership (E = `✳️any/✏️editor`)
| Track | Owns |
|---|---|
| quality | `E/⚙️engine/{🏭️reconstruction,🥽️mesh,🌫️dense,📸️sfm,🌟️feature,🏃️motion}` |
| inputs | `✳️any/🧬️schema`, `✳️any/🚪️io/📥️import`, `E/⚙️engine/{🖼️images,📷️camera,🎥️video,🗺️geo}`, import commands, `E/📌️panels/{🗂️media,🎯️calibration}` |
| tools | `E/🎭️modes`, `✳️any/👁️viewer`, the other panels, `E/🧰️kit`, `E/🎞️mesh-export`, `✳️any/🚪️io/📤️export`, new mesh-editing commands |
| runtime | framework turn loop, ledgers and import staging; `E/🧵️reconstruction-session`, `E/🚧️retained-commands` |

Need something in another track's files: message that session with the exact signature you need; do not edit there.

## Resources
16 GB of memory is shared by every session and the build: at most 3 subagents per session at a time, Sonnet for implementation, Haiku for reading. Report only what really ran.

## Gate for the next recut
- Remodel overrides `import_maximum_bytes` for photo and video imports (inputs session): live caps staged imports at 128 chunks, about 3 MiB per file.
- Depth and masks need `encode_png_gray8`, `inflate_zlib` and `decode_png_samples` in framework pixels: run `T/🐍️pixels-depth-rm.py ~/.rb/pg` right before the recut.
- Reactor and store files restored after the 20:44 sync reset (`📓️sync-overwrite-recovery-2026-12-23.md`) are not in `~/.rb/rm`; bring over only what the runtime session names.

## Shared with the Nest plugin (from 21:30)
- The Nest sessions compile framework crates through the same `build.lock`. Hold it for compiling only, batch changes into few builds, run tests after releasing it.
- **Never delete `🗑️generated/build.lock`** while either project runs, also not when cleaning `🗑️generated`.
- When the browser build ends, the coordinating session tells the Nest coordinator.
- The repo MCP servers of the four remodel child sessions were stopped to free memory; use the scripts and the `repo` command.

## Landing order (one track after the other, each green on top of live)
1. quality: surface and light
2. inputs: schema, pixels, images, camera
3. runtime: stall, no-progress error, ledger, run changes, percentage and slider
4. quality: cameras, messages, priors, inspection data
5. tools: first batch
6. runtime: storing the preview data; inputs: mapping into the run
7. tools: second batch
Whoever is not ready lets the next one go first. After each landing the others merge live into their staged copies before their next build.

## State 21:45
The browser build was stopped at 21:42 by the low-memory guard. It restarts only after the first landings (steps 1 to 3 above), so that it carries tested fixes. Until then the lock belongs to the test builds. Tell the coordinating session as soon as something has landed or a build fails for a reason outside your files. During the next browser build: no compiling, no subagents that run Bun suites.

## Pinned base (from 22:06)
Machine g1-m21 rewrites the importers and exporters of all plugins in live (ticket 26/12/23/COMPLETE-THE-IMPORTER-EXPORTER-MESH…); its `🛰️hubs` folder has not arrived, so live does not compile. Do not revert it.
- All test builds now take remodel from `~/.rb/work/base` (state of 21:43), not from live.
- Landing: merge into `~/.rb/work/base` **and** into live (three-way, keeping g1-m21's changes).
- The base goes away once live compiles again.

## Turns on the build lock (from 22:10)
Remodel keeps at most one build waiting at `build.lock`, so that Nest gets every second turn: the test scripts first take `🗑️generated/remodel-turn.lock`, then `build.lock`. Own scripts must do the same. Never delete either file.

## Fix and rebuild within one turn (from 02:15)
A single compile error must not cost an hour of waiting. Take the turn with `sh T/🐍️take-turn.sh <track>` in the background, wait for "turn starts" (use Monitor or the marker file, no polling by hand), then run your test script with `SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_TRACK=<track> …`, fix, and run it again until it compiles; at most 40 minutes. Copy the built test binaries out, `rm 🗑️generated/turn-<track>`, and run long tests afterwards. Start with `cargo check`-sized selections (your own crates) and fix all errors of a run at once.

## Next browser build takes (runtime, 24 Dec 03:20)
- No-progress error: live `PluginRuntime/⏱️command-stall/{🔣️.json,🟦️.ts}` and `🚚️handle-turn-drive/🟦️.ts`.
- Decoder ownership credit: `python3 T/🐍️decoder-ownership-fix.py` on `~/.rb/pg`.
- Reload notice: live `ShellHost`. Per-action import limit: media-jobs and its callers from `~/.rb/rm`.
- Large photos (38 MB): the endless wait is not fixed, only made visible. Paused after this: tools, runtime.
- Stall fix (03:50): `python3 -I T/🐍️command-stall-rm.py ~/.rb/pg`, then `python3 -I T/🐍️decoder-ownership-fix.py ~/.rb/pg`, both from the repo root.
