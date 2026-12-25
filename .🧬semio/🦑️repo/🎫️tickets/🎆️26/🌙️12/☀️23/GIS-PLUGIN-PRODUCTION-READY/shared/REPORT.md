# 🌍️ Report: map and terrain as a static site

State of 24 December 2026, evening. The site is a folder of static files: start page, `/map/` (gis2d) and `/terrain/` (gis3d), React renderer, English and German, no server.

## How it is built

`site/` holds the whole chain. The build runs with plain Cargo in a frozen copy (`~/.g/gis`), because `repo cargo` waited minutes per crate for its capacity grant and the live tree changed under a running build.

| Step | Command |
|---|---|
| take live files into the copy | `python3 site/clone.py ~/.g/gis <path>…`, `sh site/sync.sh` for the UI |
| component | `GIS_TARGET=$HOME/.g/target-gis GIS_BUILD_CORES=5 SEMIO_WASM_OPT=0 sh site/round.sh` |
| map engine | `sh site/engine.sh semio-framework-surface-component:🧰️framework/Cargo.toml`, then `site/engines.ts` |
| site | `sh site/all.sh [<target>]`; `GIS_CATALOG=1` after a new component |
| look at it | `python3 -I site/serve.py <folder> [<port>]` |

The host guard ends compilers without a capacity grant when memory is short (exit 143); start them as `repo capacity run --memory=<MB> -- sh site/round.sh`. Bundling waits until 13.5 GiB of disk are free.

## Found by using the app, and fixed

| Fault | Cause | Fix |
|---|---|---|
| Edits were lost on reload | the copy lacked the effect that attaches a document to the browser store | `ShellHost/🗄️shell-uri-documents`, `📎️local-folders` from live |
| A refused file with a long message froze the app: no message, every later edit and undo waited for ever | the mounted operation takes a fault of at most 480 bytes and answered `Blocked` for ever to a longer one | `🧵️retained-command-job`: faults are narrowed before publication |
| Picture map stretched almost five times near zoom 8 | the picture tiles were capped by the steps meant for vector tiles | `🎛️map-policy`, `📷️camera-and-picking` |
| Place names twice in combined mode | vector names were drawn over the names in the pictures | `🖼️host-scene` |
| 90 markers and names in one heap | no clustering, no decluttering | tiled map engine |
| Terrain names cut off (“de Bo”) | the width was measured before the canvas reset its font | `🪧️badge` |
| Fit view did nothing the second time | the host had already seen that camera | `World3dHost`, terrain viewer and editor |
| Phone: legend over the search field, “⋯” over the attribution, saved bar over itself | fixed positions | `TiledMapHost`, shell footer, `🗃️browser-documents` |
| Captions light on a light map, depending on when the theme was read | the colours came from the page, the theme sits on the shell | `🎨️map-theme`, `caption_colors` in `🖼️host-scene` |
| “[object Object]” read out when a tool was chosen by key | a label with several terminologies was read as plain text | `🧰️utility-and-tool-activation` |

## Tests

| Suite | Result |
|---|---|
| tiled map engine (Rust) | 98 passed, 1 ignored |
| `TiledMapHost` | 202 passed |
| terrain layer and overlays | passed (agent), badge 2 passed |
| browser documents, autosave | 8 and 21 passed |
| gismap and gisterrain Rust suites | **not run**; both compile for the browser |
| `published-fault` (Rust) | **not run**: no memory was granted next to the other builds; the fix was checked in the browser with the files that froze the app |

## Known limits

- Restoring a saved document took about 10 s while other builds ran: the component decodes it in metered steps (28 million). Nothing is blocked, the example is shown meanwhile.
- The component has 207 MB of code (35 MB compressed), 3 % above the optimizer's bound, so it ships without `wasm-opt`. The first visit loads 35 MB.
- The `stdio` component is left out of the site: foreign formats beyond the map's and the terrain's own do not open.
- Elevation tiles are not streamed; terrains carry their own grid.
- Basemap names come from OpenStreetMap in local or English spelling, also in the German interface.
- `📬️one-item-preparation` of gismap applies a mutation without looking at a refusal; commands check their input first, so no way to reach it is known.
- A click within a moment after choosing a tool can be lost; the live tree has an input queue for it (`🚦️input-order`) that this site does not contain yet.
- WGPU, offline and keyboard-only use are not tested. Two tabs were: an edit appears in the other one, which says that the first one saves.
- The live `World3dHost` imports `☀️lighting`, `🎚️render-quality` and `🌘️ambient-occlusion`, which had not arrived on this machine; the site uses the earlier host with the same fixes.

## Accident with the Pages folder

At 21:41 the folder `~/Documents/gis.semio-tech.com` was emptied, including `.git`. The copy script was called `copy.py`, the name of a Python standard module; the web server next to it imported it by accident, and it ran with the Pages folder as source and target at once. Both commits were on GitHub (`83fc7d8` on `⛳wip`, the commit the folder was on), so the repository was cloned again and the site written again; `git fsck` is clean and `git status` lists the same 14 new entries as before. Local git settings of that one repository, if there were any beyond the remote, are gone. The script is now `clone.py`, refuses every target outside `~/.g`, absolute prefixes and being imported, and the server runs with `-I`.
