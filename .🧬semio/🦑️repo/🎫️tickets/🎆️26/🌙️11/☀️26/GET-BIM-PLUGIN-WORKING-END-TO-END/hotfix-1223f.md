# 🩹️ Hotfix 1223f: building placement in the 3D window

State: prepared in `~/.frz/bim-1223f`, not compiled, no test run, no component built. `~/.frz/bim-1223e` was not edited.

## Run

```sh
cd "<this ticket folder>"
while IFS= read -r f; do set -- "$@" "$f"; done < hotfix-1223f-files.txt
SOURCE=$HOME/.frz/bim-1223f sh fix-cycle.sh ~/.l/3f08/c/ab8fd3a47a13 1223f "$@"
```

`SOURCE` is required: the default of `fix-cycle.sh` stays `~/.frz/bim-1223e`.

## Published state used

The published component was built from the sealed snapshot `~/.l/3f08/c/ab8fd3a47a13` (`components-150.log`, 09:09:57 to 10:01). `hotfix-1223f.patch` is 1223f against that snapshot.

- Changed after the build (modification time): only finding 73 (`🔄️full-operation/🦀️.rs`, its law, `NOT-BUILT-finding-73.md`, 10:26). Both sources were put back from the snapshot; the marker is removed in 1223f.
- `🚪️io/📤️export/🌿️gbxml/🦀️.rs` (09:00) is older than the seal and identical in the snapshot.
- The BIM plugin tree of 1223e is identical to the snapshot. Outside it, 1223e is not the built source (framework, `🌎️hub` lock and composition descriptor differ from `ab8fd3a47a13`), so build only through `fix-cycle.sh` onto the snapshot, never from a `bim-1223f` tree as a whole.

## Changed files

See `hotfix-1223f-files.txt`: the 3D window module and its unit test, the gestures module and its unit test, the fixture `🏗️placed-building`.

## The review's list, checked against 1223f

| Item | In 1223f before | Now |
|---|---|---|
| 3D drawing, window or door placement | world hit used as plan point | `grounded` in `run`, `run_context`, `run_trail` |
| Working plane, preview marks | no placement, no site datum | `working_plane`, `to_world` |
| Column base/top drag | camera in world, column in plan | `eye_of` turns the camera |
| Move drag, opening slide, wall end/corner/edge/route handles, pick on press | wrong through the same hit | fixed by `grounded`, no own change |
| Structural support/load | placed a second time on a world hit | fixed by `grounded`; `🦴️structure` is unchanged, placing a plan point once is right |
| Section box for delete/move/copy/select all | plan box against world box | `shows` turns and lifts the box |
| Host picking and marquee | right | unchanged |
| Plan crop, plan linework crop, section depth and crop | right (both sides in plan coordinates) | unchanged |
| Clash sets, clash box and camera, viewpoints | right (world) | unchanged |
| Camera view `section_box` | read by no drawing or window | unchanged |
| Typed coordinates, 2D windows | not affected | unchanged |

Laws: `the_section_box_meets_an_element_where_its_building_stands`, `the_3d_window_draws_in_the_plan_of_the_building_where_it_stands`, `a_column_dragged_in_3d_in_a_placed_building_stores_what_it_stores_unplaced_and_returns`, `the_working_plane_stands_on_the_floor_of_the_placed_storey_so_drawing_stores_the_unplaced_coordinates`. Fixture numbers come from `placed-building-oracle.py` (numpy). None was compiled or run against 1223f.

## No schema, channel or descriptor change

Compared the whole `bim-1223f` tree with `bim-1223e` (without `node_modules`, `.cache`, `target`; symlink loops under `.🧬semio` and one `📤️dist` were not followed). Only the five listed files, the two finding-73 files and the marker differ. So unchanged: every `🧬️schema` folder (snapshot, diff, mutations, inferences), window and app config schemas, command and app-channel definitions, `🌎️hub/🧩️compositions/🏙️bim` (descriptor included), every `Cargo.toml` and `Cargo.lock`. New public Rust items only: `to_plan`, `to_world`, `working_plane`, `grounded`, `eye_of`.

## Compilation units compiled anew

`python3.12 -I hotfix-1223f-units.py ~/.l/3f08/c/ab8fd3a47a13` (manifests and `#[path]` mounts, reverse dependencies, no cargo). Component: 1125 units as admitted by the build log, 952 local packages by this count (269 BIM).

| Variant | Units |
|---|---|
| a: placement | 20 |
| b: a + S3, S4, S5, S7 | 82 |
| c: b + finding 73 | 426 |

Files of S3, S4, S5, S7 (`model-graph-dependency-audit-1224.md`, hunks in `graph-deps-1224-live-reviewed.patch`), under `🧬️schema/💡️inferences`: `🧮️quantities`, `🪧️annotation-layout`, `🏷️effective-properties`, `⚠️diagnostics`, `🕸️model-graph/🧮️compute` (the S5 call); tests: `🕸️model-graph/🧪️tests/📈️incremental` and the fixture `🪢️declared-reads`. None of them is in 1223f. Finding 73: `🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs` and its law.

## Elevation in the demo house

`python3 -I hotfix-1223f-elevation.py`. Demo: site elevation 100, building 0, four ground walls. The published guest states the working plane at z = 0 while the house stands at z = 100. Default 3D view (auto-framed, three-point, fov 50), canvas 1200 by 800, click at pixel (600, 467), where the floor point plan (4, 3) is seen:

- intended plan (4.0, 3.0)
- stored plan (-90.4, 118.4)
- offset (-94.4, +115.4) m, 149 m

With 1223f the plane is at z = 100 and the same click gives the intended point. Confidence: high that walls land about 150 m away (the offset is 100 m of height divided by the view slope, read from guest and host code); the decimals assume the host camera as computed, before snapping, and nothing was run in a browser. A landscape canvas of another size gives the same offset for the same floor point.
