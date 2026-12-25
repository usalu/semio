# 🏙️ Many objects in one CAD window (launch blocker)

## What an "item" is

An allocation credit of the retained UI reconciler, not an object: one per node record and per allocated page of what a node owns (`🖱️ui/🧠️runtime/🧱️primitives` `🚧️limits`, `📊️census`). One surface may hold 4097 items and 8 MiB (`SurfaceReconcileLimits::default`) in 128 nodes. CAD published its scene lanes (meshes, instances, pick rows) inline as paged text nodes under the surface, so items grew with the lane bytes and about 200 boxes filled them.

## Done (step 1)

| Change | File |
| --- | --- |
| World windows publish through window scene resources when the receiver pages (`publish_world_scene_for_pane`); without paging the old inline surface | `ANY/✏️editor/🎭️modes/✏️edit`, `ANY/✏️editor/🦀️.rs` |
| Meshes named by content: equal meshes held once, unchanged ones not resent; content a publication names for the first time is pushed with it | same, `ANY/🚪️io/🗺️geometry-import/🌍️world-scene` |
| Lanes longer than one page are cut at content-defined boundaries (`content_chunks`), so an edit changes only the segments it touched | framework `🔌️plugin/🪟️window` |
| The page reader keeps segment text it holds and asks only for the changed segments | renderer `🗣️Interpreter/🚚️surface-scene-lanes` (live and `~/.sbc/w`) |
| Instances no longer carry `selected`/`hovered` (the host paints both from the selection lane); hover no longer rebuilds the lanes outside a picking tool | `ANY/✏️editor/🎭️modes/✏️edit` |

`ANY` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Limits of this path

- 128 KiB of lane text per publication (one turn each): load time grows with the lane bytes.
- A segment is at most 4 MiB; a surface carries about 90 segment markers; a lane is cut into about 16.
- Content: at most 96 meshes or 768 KiB per publication.
- No object-count ceiling below several thousand objects from these; not measured.

## Run

- `cargo check -p semio-s-artifact-cad-cad-editor`: passed (own clone of `~/.sbc/s` plus these files).
- Segment reuse of the page reader: run with node on a copy of the class, passed.
- vitest of the Interpreter suite does not load: missing fixture `🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🪟️tree-window-growth.json` (not from this change).
- Rust tests (plugin window, CAD editor units): handed to a61a, 4th in that queue.

## Merged drawing (in `~/.sbc/w` and live)

The other machine's `🧩️merged-layer` and `🧱️merged-chunks` arrived in the live tree at 23:25; only `🌳️box-tree` was missing. Wrote it (`🧱️instance-layers/🌳️box-tree`, checked against a walk over every box) instead of a second implementation. `~/.sbc/w` got `🧱️instance-layers` (without `🧊️instance-node`, which keeps its own change) and `🎨️mesh-render/🪟️surface-look`; its previous folder is in the scratchpad.

- Merged chunks per material and state, one draw and one outline draw per chunk, picking by triangle range with the section plane, an edit rewrites its range only, parts under 1.5 px are left out.
- Split off: only the solid whose components are picked or shown (`worldComponentSplitIds`).
- New `tint` on an instance (`#rrggbb`, painted while no hover or selection styles it) in all three draw paths; CAD sends it for the groups of a boolean tool. The instance `color` CAD has always sent is **not painted by the web host** (neutral grey before and after), so the group tint reported earlier never showed; it does with the next guest.

### Bench with the real host (`world-host-bench.sh`, host of `~/.sbc/w`, headless Chrome, Apple M4, 1600×1000, orbit and zoom)

| Boxes (distinct meshes, owned topology) | Settled | Frame (median / p95) | Draw calls | JS heap |
| --- | --- | --- | --- | --- |
| 200 (below the 512 threshold: a node each) | 0.55 s | 16.7 / 16.7 ms | 434 | 28 MB |
| 1,000 | 0.55 s | 16.7 / 16.7 ms | 33 | 27 MB |
| 5,000 | 0.67 s | 16.7 / 16.8 ms | 39 | 67 MB |
| 1,000 with section and tints | 0.89 s | 16.7 / 16.8 ms | 37 | 32 MB |

16.7 ms is the display rate (60 fps). A click selected the box under it in every run; screenshots showed selection, X-ray with hidden edges, section caps and tints. The bench feeds the lanes directly: it does not measure the guest, the page transfer or one more box. Component suite of the live host: 24 of 26 (two fail in `world3dComponentOccluded`, which is not this change).

## Limits between 1,000 and 5,000 solids in a document

| Limit | Value | Where |
| --- | --- | --- |
| Solids in a document | 1,000 | `CAD_OBJECT_TOPOLOGIES_PER_DOCUMENT` |
| Solids one step creates | 512 | `CAD_OBJECTS_PER_COMMIT` |
| Parts an import keeps apart (more become one object) | 512 | `CAD_IMPORT_MAXIMUM_OBJECTS` |
| Children one composed commit group takes | 1,024 | framework `PRIVATE_CHILD_GROUP_MAXIMUM_CHILDREN` |
| Items of an artifact store preparation | 512 | `CAD_ARTIFACT_STORE_MAXIMUM_ITEMS` |
| Ids of an isolation | 1,000 | `CAD_ISOLATION_MAXIMUM_IDS` |
| Pick rows of a picking tool | 192 | `CAD_PICK_TARGET_LANE_BUDGET` |
| JSON model import | retained-clone byte overflow at house size (see `io.md`) | open |

I did not find af25's single source of limits in the tree; these are the constants as the code holds them.

## Refused before the document changes

- One step over 512 solids or a document over 1,000: `cad.too-many-objects`, checked before any mutation, now from the fault notice table in English or German with the counts.

## Guest side of these changes

`cargo check` of the CAD editor and viewer passes on a clone of `~/.sbc/s` with the live files. The live `✏️edit/🛠️tools/🧭️transform/🦀️.rs` mints ids with `next_cad_id` (per a61a that is their id fix, now UUID based; an earlier note here called it missing); `~/.sbc/s` keeps the seeded version, so the patch carries only the notice block for that file.

## Handed over (`next-guest/`)

- `01-many-objects.patch` with `files.txt`: step 1, `tint`, the notice and two laws, as a diff against `~/.sbc/s` (`patch -p1 -d ~/.sbc/s`). `cargo check --tests` of the CAD editor and viewer passes; the tests themselves are not run. New law: 200 boxes and 20 spheres publish in at most 128 nodes. Web host files are already in `~/.sbc/w`.
- `02-limits-5000.patch`, for the guest after that: 5,000 solids per document and per isolation, with the law at 1,000, 2,000 and 5,000 (imports of 512, save, reopen). Compiles; not run. Apply only after the reader limits and the loading are proven. Unchanged on purpose: 512 per step and per import (the law steps), 1,024 children per commit group and 512 store items (not reached by a step of 512; an edit that drops more than 1,024 solids at once would still meet the former), 192 pick rows of a picking tool.

## Open

1. Numbers that need a guest with step 1: one more box, tab memory, first paint, drag preview, 200 fillet solids, edge pick.
2. Identical meshes share an instanced draw only if `meshId` is the content key.
