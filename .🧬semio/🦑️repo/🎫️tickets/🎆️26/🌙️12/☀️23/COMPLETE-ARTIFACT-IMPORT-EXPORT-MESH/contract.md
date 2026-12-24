# Conversion mesh contract

Every child session of this ticket follows this file. Background and the edge recipe: `audit-runtime.md`. The per-artifact edge tables: `audit-*.md`.

## Shape

- One graph of `IoEntry` edges. An artifact does not convert to every other artifact directly: it has edges to and from its natural hubs, and the hubs connect to each other.
- Hubs are the `s.stdio.semio@v1/<subset>` dialects: `mesh`, `brep`, `drawing`, `image`, `document`, `presentation`, `table`, `text`, `value`, `graph`, `flow`, `model`, `cad`, `kit`, `object`, `animation`, `video`, `audio`.
- Hub to hub edges carry the change of representation, for example brep -> mesh (tessellate), mesh -> drawing (project), drawing -> image (rasterize), image -> drawing (place the image). They live with the hubs, never in an artifact plugin.
- File formats connect to hubs, and each has an edge to and from its carrier (`framework.io.binary` or `framework.io.text`).
- `IoEntry` replaces `ComposerEntry`. New edges are `IoEntry` rows only. No bridge or compatibility layer between the two registries.

## Meaning of "perfect"

- `Exact`: importing the export restores an equal snapshot. `Canonical`: equal after normalization. `Semantic`: same meaning, different structure. `Lossy`: information is dropped.
- Declare the strongest fidelity that a test proves, and no stronger.
- A lossy edge returns a typed diagnostic for each kind of information it dropped. Never drop silently, never emit a placeholder.
- A pair with no meaningful conversion (for example audio -> brep) is listed in the matrix as unreachable with a reason. Do not invent geometry or content to make a pair pass.

## Adding an edge

Follow the recipe in `audit-runtime.md` section 1: trait impl, row built by a constructor, the artifact's declared entries, Cargo manifest, TypeScript mirror, parity fixture, committed descriptor, behaviour test with a third-party reader of the output.
Reuse converters that already exist in the artifact. Where one exists but is never registered, register it rather than writing a second one.

## Shared worktree

- One shared worktree, no branches, no worktrees, no git command that changes state.
- Edit only the paths your brief names. Need a change elsewhere: message the coordinating session.
- `coordination-layout.md` lists layout paths owned by another session.
- The tree is built live by others: keep it compiling, land related edits together.
- The machine has 16 GB of memory: at most one build or test run at a time per session, always through `repo`, narrowest target. Do not kill processes you did not start.
- Report friction with `blocker_report` and keep working.

## Reporting

Each session writes `report-<name>.md` in this folder: edges added with fidelity, tests run with their exact result, anything unverified or not done. A test that was not run is reported as not run.

## Payloads between hops

- The payload on an artifact or hub dialect is always that snapshot's own binary pack (`ArtifactPack`), so the next hop can decode it. A payload on a carrier is the raw file.
- An artifact's edge to a hub emits the hub snapshot's pack; its edge from a hub reads that pack. Use the hub's snapshot type, never a copy of it.
- Units, up axis and handedness are converted inside the edge that crosses the difference. State the convention of the artifact in the edge's doc line and test it with an asymmetric shape.

## Edges each artifact needs

- To and from each natural hub: solids -> `brep` and `mesh`; surfaces and point clouds -> `mesh`; vector content -> `drawing`; pixels -> `image`; prose -> `document` or `text`; rows -> `table`; nodes and links -> `graph` or `flow`; plain records -> `value`.
- Importing less structured content into a more structured artifact creates the smallest valid document that contains the content (for example a puzzle type whose representation is the mesh). It must not guess structure that was not in the source, and it returns a diagnostic naming what is missing.
- Keep a direct edge to a file format only where it preserves more than the route through the hub. Remove direct converters that preserve no more.
- Replace every empty `register() {}` leaf you touch: register the edge or remove the function.

## Work split

| Session | Owns |
|---|---|
| runtime | framework host, descriptor schema, routers, UI, MCP |
| hubs-geometry | typed `IoEntry` constructor and `fidelity` on the typed serializer traits (`🔌️plugin/🚪️io`), `✉️base`, `🔗️conversions`, subsets mesh, brep, cad, model, animation, object, kit |
| hubs-media | subsets drawing, image, document, presentation, video, audio, text, table, value, graph, flow |
| puzzle-block | plugins puzzle, block |
| lowpoly-remodel-procedural | plugins lowpoly, remodel, procedural |
| cad-bim-process | plugins cad, bim, process |
| fem-gis-wfc | plugins fem, gis, wfc |

Root `Cargo.toml`, `Cargo.lock` and generated descriptors are shared: make the smallest edit, re-read right before writing, never reformat.
| formats | every stdio format artifact except `🧿️semio`: carrier edges, missing codecs, IFC rows |
| layout | layout `✳️any/🚪️io` within the limits of `coordination-layout.md` |
| draw-raster-note-writer | plugins draw, raster, note, writer |
| media-misc | plugins animate, shooting, sequence, forms, playbook, sourcing, space, demonstrator |

DWG has two dialects in use, `ac1018` (draw, note) and `ac1024` (layout, lowpoly, hubs). Name the one the bytes really are; the `formats` session decides whether both stay.

Further owners: `graphs` has plugins dag, flow, reasoning, trinity, vcs, mathematical, imperative. `engineering` has plugins architect, energy, norm. `matrix` has the all-pairs test under `🌎️hub/🧩️compositions/🧪️tests/` and `matrix.md` in this folder.

## Composed artifacts

- An artifact whose snapshot only holds handles to child documents (cad panes, breps, drawings; `object`, `kit`, flow and others) travels as a document archive carrier: `semio_os_channel::encode_document_archive_bytes` of the parent pack, an empty parent history and the members. `serializer_entry` already reads that carrier and hands the members to the serializer as `ArchiveChildren`.
- The import side is `deserializer_entry_composed` in the io mechanism, built by the `cad` agent: it returns the parent together with its members and emits the same carrier (signature and example: `composed-pattern.md`). With no members it emits the plain native pack. Use it for every import into a composed artifact; do not write a second one.
- Never register an import that returns only the parent of a composed artifact: its content would be lost silently.
- Whatever opens an imported payload as a document must accept the carrier; the `runtime` agent owns that.

## Pace (user instruction, 2026-12-23 evening)

The account has a weekly usage limit and was stopped by it once. Finished work comes first:

- Complete one edge at a time: converter, registration, test run, line in your report. Only then start the next. Never leave several half done.
- Order your edges by value: the main hub in both directions first, side edges last.
- No subagents. Read only what the current edge needs; use the audits and patterns instead of exploring again.
- One build at a time, narrowest target, and no repeated polling while it waits.
- If something blocks an edge, note it in the report and move on. End your turn when the main edges are done and list the rest as open.
