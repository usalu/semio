# 🦭️ Framework fixes in live that `~/.frz/ccx` lacks (2026-12-24)

Read statically. Nothing was compiled or run; the only checks are file comparison, `patch --dry-run` on ccx, a scratch copy for the patch stack, and searches. `E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `M` = `🧰️framework/🔨️modules`.

573 files of `🧰️framework` differ (390 without tests, fixtures, generated). Not read: `🦑️repo`, `📚️course`, `🐾️pets` (beyond a glance), most of the MCP diff. wgpu and MCP changes are listed only where they matter (the website is React).

## Read this first

1. **`site/source.sh` overlays `🧰️framework` from live, not from ccx.** If the website is built with these scripts, it takes live's framework, including the broken parts below. Check which tree the build really uses.
2. **Do not copy the live framework whole. Live does not compile (read, not built):**

| Live file | Why |
|---|---|
| `OS/🔌️plugin` `ToolRunRef` sites (bundle, ctx-builders, close-maintenance, maintenance-ladder) | call `tool_machines.provisional_revisions()`; no such function anywhere in `🧰️framework` |
| `OS/♾️infinite/🌍️world/🎛️host/🦀️.rs` | `set_handle_drag_bindings` builds `WorldHandleBindings` without `activate`, which `🧲️handle-drag` still has |

Also a likely lost edit in live (ccx is right): the wgpu `♿️accessibility-dispatch-and-focus` no longer names Email, Url, Tel, Time, DateTime (they now read "other").

## A. ccx is broken or loses work; small and self-contained

| # | Fault | Files | Sure | Copy to ccx |
|---|---|---|---|---|
| A1 | Build error: `mod silhouette` mounted twice (E0428) | `OS/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🦀️.rs` (delete ccx lines 41-43), `🔷️silhouette/🦀️.rs` (`use self::…`) | high | yes, both files |
| A2 | A history transition with composed members (tag 8) does not decode: "payload tag is unknown". ccx encodes `HistoryTransition::Members` but its validator has no tag 8 | `OS/📡️spr/📜️history/🛬️decode/🔀️transition/🛂️payload/🦀️.rs` + `🧬️schema/🔣️.json`; `OS/📡️spr/🦀️.rs` export line | high (missing arm); how often it is hit: unknown | yes; `MEMBER_PARTS_MAXIMUM` exists in ccx |
| A3 | A later folder load that fails or is cancelled leaves the old document attached and autosave overwrites the newer file | `E/🏛️ShellHost`: `🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts`, `🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🟦️.ts`, `🧵️backbone-worker/📬️document-event-messages/🟦️.ts`, `🛂️directory-route/🔶️catalog/🟦️.ts`, new `🚫️unloaded-document/{🟦️.ts,🪧️notice/🟦️.tsx}`; in `🏛️ShellHost/🟦️.tsx` only the import and `<UnloadedDocumentsNotice locale={uiLocale} />` | high (tests run in live) | yes: the files whole, `🟦️.tsx` by hand |
| A4 | Undo/redo rerun after its own stale fault: one Ctrl+Z undoes two steps (finding 72) | `E/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts` | high | yes, whole |
| A5 | Undo does nothing after a reload: the shell takes a new session id (finding 66, shell half) | `undo-after-reload-ccx.patch` (already live) | high | yes, applies to ccx |
| A6 | Same finding, guest half (reloaded clock stamps behind kept ones) and no refusal text. **In neither tree** | `undo-clock-guest-ccx.patch`, `undo-refusal-guest-ccx.patch` | medium | yes, both apply (also stacked with A5); Rust uncompiled |
| A7 | Redo order wrong when a members-only group is older than the parent's undone group | `OS/🔌️plugin/🧵️instance/🧷️command-routes/…/🧊️reserved-routes/🦀️.rs`, `🪆️children/…/📨️dispatch/🦀️.rs` | high | yes, both |
| A8 | Sleep or a hidden tab counts as waiting: document load / store initializer die of "no progress" | `OS/🔌️plugin/🗃️document/`: `🗄️document-archive-load`, `🧾️store-replacement-vocabulary`, `🧰️store-replacement-initializer-and-retirement`, `🔁️store-replacement-admission-and-member-drive`, `🦀️.rs`; `🪜️maintenance-ladder/…/🚦️archive-stall-policy/{🦀️.rs,🔣️.json}` | high | yes, as one set |
| A9 | PNG chunk length overflows (panic on wasm32 for a hostile file) | `M/🔲️pixels/🧱️png-chunks-and-header/🦀️.rs` | high | yes |
| A10 | The browser host drops the `request-media-frames` effect | `M/🎭️actor/🖼️wire-turn/🟦️.ts` | high | yes |
| A11 | A program's refusal of a picked file is thrown, not shown; a blocked file chooser never reports | `E/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`, `E/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts`, `…/🧾️transfer-checkin-tutorial/🟦️.ts` | high | yes, the three |
| A12 | A guest answering "more work" forever spins without end | `E/🔌️PluginRuntime/⏱️command-stall/{🟦️.ts,🔣️.json}`, `🚚️handle-turn-drive/🟦️.ts` | high | yes, the three |
| A13 | A refused pure command fails the whole exchange instead of answering a fault; a media export's own refusal is masked | `OS/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs` (**PureCommand hunks only**), `OS/🔌️plugin/🧵️instance/🪢️members/…/🎞️media-transfer/🦀️.rs` | medium | yes; the other hunk of the exchange file needs two new Cargo deps and is not a fix |
| A14 | Opening a large document takes one replay turn per job step (looks stalled) | `OS/🏪️store/🏗️initialization/🔁️replay/🦀️.rs` | medium (speed) | yes; apply before or after A6, which touches the same file |
| A15 | Vite dev preamble injected into a production HTML | `OS/🧑‍💻dev/🔌️vite-plugins/🔖️source-freshness/🟦️.ts` (`!ctx.server`) | high | yes, one line |
| A16 | A build from an owned source snapshot publishes products under one root and reads another | `OS/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts`, `OS/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🟦️.ts`, the `productsRoot` lines of `OS/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts` | medium (matters if the site build runs from a snapshot) | yes; the rest of the vite config needs new features |
| A17 | `world` facade mounted on `wasm32-wasip2` although its dependencies are declared for other targets only | `OS/♾️infinite/📦️packages/🦀️rust/🦀️.rs` | medium (only if a guest build includes this crate; the BIM component built without it) | yes, the `cfg` lines |

## B. UI faults, visible on a website, self-contained

| # | Fault | Files | Sure |
|---|---|---|---|
| B1 | Selected faces/edges/vertices of analytic instances are not highlighted | `E/🌐️World3dHost/🧱️instance-layers/🟦️.tsx` | medium-high |
| B2 | Computed `oklab`/`color()` paints fall back to the fallback colour (section cap, neutral edges, glb z-fighting) | `M/🖱️ui/🎨️styling/🌓️theme/🌈️color/🟦️.ts`; `🎨️mesh-render/🖌️mesh-style-palette`, `🧩️glb-surface`; cap: `🌍️scene-lanes` + `📏️modelling` | medium |
| B3 | A canvas loses its element when rows appear beside it | `E/🗣️Interpreter/🧱️node-tree/🟦️.tsx` | high |
| B4 | Bottom floating bars cover window content | `M/🖱️ui/🧱️elements/🚧️WindowContentDeadLine/🟦️.tsx` | medium-high |
| B5 | Brush outline missing (faces matched by exact vertex order) | `E/🗺️WorldTerrainLayer/🖌️brush/⭕️outline.ts` | medium |
| B6 | Map: context menu leaves a drag or marquee running; wgpu focus zooms to the mirrored y | `E/🧭️TiledMapHost/👆️map-pointer/🟦️.ts`; `M/🗺️surface/🗺️tiled-map/🏛️map-host/📷️camera-and-picking/🦀️.rs` | medium-high |
| B7 | Elevation tiles shown without their required credit | `E/🗺️WorldTerrainLayer/🗺️overlays/🟦️.tsx`, one line in `E/🌐️World3dHost/🟦️.tsx` (skip its navigation-hint line) | medium |
| B8 | A tool run started from a menu goes to a window that cannot show it | `E/🛠️ShellHelpers/⏯️tool-run-window/🟦️.ts` (new), `input-funnel/🟦️.ts`, `⚡️host-effects/🔁️dispatch-media…`, `📦️packages/🟦️typescript/⏯️tool-run/🟦️.ts` export | medium |
| B9 | Tool run: retract to zero is lost; the result view vanishes across a rebase | `M/⏯️tool-run/⏱️tick-writer`, `📊️progress/🪟️presentation/{🦀️.rs,🧬️update,🌱️seed}`, `📨️payload/🌊️stream` | medium; the set goes together. The `ACCEPT_STALLED` / `provisional_revisions` work is **not** finished in live |

## C. Fixes that only matter with features ccx lacks

| Fault | Needs |
|---|---|
| Autosave attached before the example is in (finding 63b) | browser data folder (`🏛️ShellHost/🗃️browser-documents`, `🏪️store/👷️worker/📁️folder/🌐️browser`, new, about 600 lines) |
| Native hosts: deadlines expire while the Mac sleeps (`awake_instant`); context funding runs out (succession on the owned ABI, `renew`) | MCP/hub only; 04:25-04:39 batch, large, not for the website. The browser path (`admit_wit`) already takes a succession in ccx as far as read; medium-low on that |
| MCP: archive load wall 300 s → 1800 s, capacity 128 → 512 MiB | MCP only |
| `store-gate`, `light-lane`, `native-build` admission | repo build tooling only |

## D. Fix patches in the ticket, applied to **neither** tree

Dry run on ccx (`patch -p1 --binary -E -F0`). All Rust in them is uncompiled.

| Patch | Fault | On ccx | Advice |
|---|---|---|---|
| `undo-clock-guest-ccx`, `undo-refusal-guest-ccx` | A6 | applies | take |
| `1223d-crash-late-result-page` | guest panic on a late acknowledgement (findings 65/73 family) | applies | take |
| `history-id-guard-1223` | saved documents that never open again (identity limit) | applies (the `-1224` variant fails on ccx) | large (60 files); only with a compile run |
| `split-durable-group-1223` | part of that chain | applies | with the guard |
| `history-copy-1223`, `history-rescue-1223(-1224)`, `load-generation-1223(-1224)` | rescue of over-limit documents; stale whole-document write | 1, 13, 7 failed hunks | leave |
| `load-failed-no-overwrite-1223-wgpu`, `…wgpu-notice…` | A3 for wgpu | applies | only for wgpu |
| `large-coordinates-1223-framework`, `regions-origin-1223` | areas and rooms wrong at national coordinates | applies | take if georeferenced models are shown |
| `large-coordinates-shared-1223` | same, shared helper | 5 failed hunks (ccx's triangulation differs) | leave |
| `predicates-shared-1223` | weak geometric predicates | applies | optional |
| `1223d-cold-retire-two-reads` | guest load fault on cold retirement | applies | not reviewed |
| `tree-reveal-framework-1223` | feature | applies | not a fix |
| `retire-chunk-1223.patch.held`, `decode-chunk…held` | speed | held by review | do not take |
| `site/history-stale-1223e` | A4 for the 1223e sources | 1 failed hunk | use A4 |

ccx is ahead of live in triangulation (`⚖️turn`, `in_circle2d`), brep files and `schema-document-index/…/bim.json`: do not overwrite those from live.

## Order

1. A1, A15, A16, A17 (build).
2. A5, A4, A3, A6, A2, A7 (lost or wrong work).
3. A8, A12, A11, A10, A9, `1223d-crash-late-result-page`.
4. A13, A14, B1-B7.
5. B8, B9 only with time for a type check and a compile.

Then TypeScript type check and `cargo check` including `wasm32-wasip2`; nothing above is verified by a compiler.
