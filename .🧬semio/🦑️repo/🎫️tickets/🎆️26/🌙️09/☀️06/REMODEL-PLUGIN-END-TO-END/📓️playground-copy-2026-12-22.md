# Playground copy — 2026-12-22 / 23

`T` = this ticket folder. Generated output: `T/🗑️generated/playground`.

## State (2026-12-23 00:55)

| Item | Value |
| --- | --- |
| URL | http://127.0.0.1:60345/?example=demo (also `demo-session`, `synthetic-orbit`) |
| Component | release, built 00:32, `core.wasm` sha256 `ec57cb19cf9bc0d5…`, served bytes verified |
| Component source | remodel from `~/.rb/good` (stamp 22:03:44); framework = frozen cut in `~/.rb/pg` |
| Saved copy | `~/.rb/component-0032/` (modules, report, build log) |
| Boot check | all three examples: windows Model and Frames, no console errors, no failed requests (45 s each) |
| Not checked | interaction with the new component, photo and video import, reconstruction, viewer role |

A newer `~/.rb/good` (stamp 2026-12-23 00:55:12) is not in the served component.

## Why a copy

The sync delivers files one by one, so the live tree often imports files that have not arrived. The playground is built and served from `~/.rb/pg`, outside the sync.

## Making and refreshing the copy

`python3 T/🐍️playground-copy.py` (repo root). **Do not run it while the framework cut is frozen for the Hub acceptance.**

| Path in the copy | Source |
| --- | --- |
| framework, `✏️s`, `🌎️hub`, root Cargo files and scripts | `~/.rb/rm` (only read) |
| `✏️s/🔌️plugins/📸️remodel` | `~/.rb/good` |
| `✏️s/🔌️plugins/🗄️stdio` | live, mirrored |
| framework `.ts`, `.tsx`, `.css`; three declaration and retirement `.rs` files; files the copy lacks | live |
| files under `~/.rb/holds/*` | held version instead of the live one |
| missing modules | live once arrived, else `T/🐍️standin-*` |
| `.deps/` | APFS clones of the module cache, links retargeted |

`T/🐍️playground-crates.py` adds crates that manifests name and the copy lacks. `📏️layout …/🃏️card-host` exists nowhere (live inconsistency) and gets an empty manifest.

Remodel-only update, framework untouched:

`rsync -a --checksum --delete --exclude node_modules --exclude target --exclude '🗑️generated' ~/.rb/good/✏️s/🔌️plugins/📸️remodel/ ~/.rb/pg/✏️s/🔌️plugins/📸️remodel/`

Copy-only differences: five stand-ins (gesture keys, open-window effect, argument picks, view-fit flight, node-graph wire drop; no tests, originals may differ), a merged duplicate import of `FRAMEWORK_SETTINGS_PANEL_ID` in the command registry (live defect since 18:27), trimmed doc lines in `🗄️document-archive-load/🦀️.rs` (source size limit).

## Commands (repo root)

| Command | Purpose |
| --- | --- |
| `sh T/🐍️playground-serve.sh release` | serve on 60345 with existing artifacts |
| `sh T/🐍️playground-serve.sh release --prepare` | same, but builds missing activation inputs |
| `SEMIO_PLAYGROUND_REFRESH=off sh T/🐍️playground-component.sh` | build the release component from the copy as it is |
| `node T/🐍️playground-probe.mjs <url> <png> <seconds>` | headless Chrome: canvases, windows, errors, failed requests |

Stop the server: `pkill -f "dev playground remodel react release"`.

## Manual state in the machine store

The release profile lacked two things for `--serve-existing`; both were copied from the prototype profile under `/Volumes/SemioBuild/state/b/p/m/browser/`:

- `release/sessions/remodel` (playground session)
- `release/wasm-packages/` (NodeGraph, editor and surface packages, prototype bytes)

The shell therefore runs prototype framework packages with a release remodel component. Release packages were not built; `--prepare` builds them after `release/wasm-packages` is removed.

## Component build history

| Run | Result |
| --- | --- |
| 1, 9 | killed by the host warden, host memory critically low |
| 2 to 5 | files removed by the repo's low-disk cleanup of `~/.l`, missing manifests, source size limits |
| 6 | `E0599` from the copy's own mix of held `🌫️dense` and newer engine code |
| 7 | stopped for the switch to `~/.rb/good` |
| 8 | all units compiled; the final unit's `.d` file vanished during the build |
| 10 (23:27 to 00:32) | success after one automatic repeat for compiler admission; no compile errors |

## Open points

- `repo` refuses to run inside the copy (launcher built for another checkout), so the session and packages could not be produced through it.
- The server logs a `MaxListenersExceededWarning`.
- `semio_hub_remodel` peaked at 2016 MB compiler memory, above the 1536 MB library budget.
- With the old component an interaction logged action `setHover` dropped from window kind `remodeling-main`; not rechecked.
- Free disk was 13 to 18 GB, at times below the 14 GB floor.
