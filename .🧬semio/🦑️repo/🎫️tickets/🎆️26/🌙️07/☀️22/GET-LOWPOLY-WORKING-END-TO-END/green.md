# Green run, 2026-12-23/24: stopped before `check-full GOOD`

## State
- `check-full GOOD`: not reached. Browser build: not run. Lowpoly tests: not run.
- Nothing was taken out of lowpoly sources. No lowpoly compile error was reached: every run stopped in framework or stdio code.
- The check loop and lane runs are stopped.

## Obstacles
1. Disk: 25 GiB free. The build guard waits below 26 GiB and aborts below 20 GiB.
2. `~/.l/lp` disappeared twice (about 22:57 and after 23:53). Who removes it is unknown.
3. A large change in `🧰️framework` and `🗄️stdio` (about 22:00 to 22:49) is incomplete in the live tree. Referenced but missing: `🚪️io/🧭️route`, `🔤️text-overlay/📏️lines`, `🖥️host/🔗️external-link`, `📇️registry/🚚️carrier`, `semio_plugin::{IoFidelity, Notice, Noticed}`.

## Edits
- Live tree: `🔌️plugin/📜️declaration/🎞️media/🦀️.rs`, added the missing `notices: Vec::new()`.
- `lowpoly-native.sh` now runs `lowpoly-unflight.py` before each build (does nothing once `🚚️carrier` exists live; remove then).

## To resume
1. Free disk to well above 26 GiB and find what removes `~/.l/lp`.
2. When the live tree is complete again: `python3 lowpoly-freeze.py`, then `zsh check-loop.sh` in the background.
3. While it is not: `lowpoly-freeze.py`, then `lowpoly-rewind.py ~/.l/3f08/xlsx-memory 197001020000`, then `lowpoly-manifests.py`. This path never got as far as compiling.

## Resumed by the coordinator, 24 December 01:35
- The refactor has arrived in the live tree; `carrier` now lives in `📇️registry/🧬️contract/🚚️carrier`. The copy is a fresh freeze of live, without rewind or cut-outs. `lowpoly-unflight.py` is no longer called: it looked for the old path and would have cut working code.
- The copy moved from `~/.l/lp` to `~/.lp/src` (last good state `~/.lp/good`). `~/.l` is the managed snapshot area of the build system. What removed the copy there is still unproven.
- Old lowpoly caches deleted (about 9 GB); 34 GiB free.

## 02:20, repairs after two full checks on the fresh copy
Both checks compiled the whole framework (about 10 minutes each). Repaired in the live tree:
- `🧬️schema/🔺️diff`: `lowpoly_drifted_target` and the `topology` argument of `lowpoly_selection_motion_diff` were used everywhere but missing; restored as described in `multiuser-2026-12-23.md`.
- Binary tags: `create-group`/`reorder-paint-layer` shared 24 and `delete-group`/`duplicate-paint-layer` shared 25. The paint pair is now 28/29 in the descriptors and `📡️.protocol.semio`, as `🛰️.proto` already said.
- Framework verb list: `splice`/`Spliced` added in Rust, JSON schema, both policy lists and the fixture.
- OBJ: `🗃️natural/🦀️.rs` declares `🧱️mtl` again.
- Mesh export of stdio: imports in DWG and LAS, moved value in BREP, `serializer_io_entry_of` and `deserializer_io_entry_of` exported from the plugin crate.
- Deleted for disk space: `~/Library/Caches/semio/x/b/{d,t}`, a dependency store last written on 17 December and referenced by nothing.

## 02:35, every lowpoly library compiles
`check-full` at 02:30: all libraries of the artifact workspace compile, the editor included. The lane also requires that before `check-full GOOD`. Still failing are test targets that use older framework interfaces (`close_with_self_funded_context`, `OriginalTurnFailure.message`, `RetainedAllocationEffect`, the SQLite codec's extra argument, `LowpolySnapshot.groups`).
- Io: see `peer-io-2026-12-24.md` for the split with another machine and the private overlay.
- Hub: the IFC catalog packages were deleted from the live tree at 00:34 while still in use. The overlay carries them from a snapshot; the live tree is unchanged and a blocker is filed. Remove them from `~/.lp/overlay` when live resolves again.

## 07:05, component accepted, page prepared
- `wasm-9` (03:43) passes the framework's complete app definition check and is published. Fixed on the way: layout sizes are fractions, a single window is the root stack, windows list actions only (the UV verbs are commands).
- The committed lowpoly descriptor is regenerated from that component (host channel 27). The generated plugin list is empty for all other plugins until theirs are.
- Page: `component-to-page.sh <wasm-name>` builds, publishes and prepares; `lowpoly-serve.sh` with `FAST=1 PREPARE_ONLY=1` prepares only. `~/.lp/page.sh` serves and must run under a grant (`repo capacity run --memory=2048`), otherwise the memory warden ends it after 40 seconds. The preview launcher cannot be used: macOS keeps it out of Documents, so it cannot ask for a grant.
- Private stand-ins in `~/.lp/overlay` for files of other workers that have not arrived: GIS manifest fields, map place search, terrain labels.
- The Terminal panel tool can wait hours for the user's approval; it cost 03:52 to 07:01.

## 24 December 09:40
- 07:10: the shell rendered for the first time and lowpoly started in it. Two start faults fixed since: six tools without a publication contract (now also a compile-time check), and `selectAll`, which the framework registers itself. Lowpoly's own command is gone; `interaction_topology` lists what the framework's verb can take.
- `wasm-11` (published 09:35) holds both fixes and has not been opened yet. It waited 71 minutes for memory and compiled for 90 seconds.
- 09:37: the fleet store 192.168.178.70 (NFS) stopped answering. `repo` checks a file on it before every command, without a time limit (`🛰️ensure/🦀️.rs`, `is_file` on the roster), so every `repo` command on this machine hangs, the page server's grant included. Report as a blocker when `repo` answers again: the check needs a time limit.
- Deployment: `~/Documents/lowpoly.semio-tech.com`, GitHub Pages, branch `⛳wip`, holds `CNAME` and `README.md`. The user commits and deploys. The XLSX session builds the shared static site command (splitting files over 100 MB, no COOP/COEP headers, notice for browsers without JSPI); lowpoly uses it with variant `lowpoly`.
