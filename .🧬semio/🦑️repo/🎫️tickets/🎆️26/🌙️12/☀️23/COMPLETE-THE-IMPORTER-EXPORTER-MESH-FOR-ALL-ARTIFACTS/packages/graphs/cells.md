# Work package `graphs`: cells

State 2026-12-23 23:00: **no cell is verified.** Nothing below has been compiled or tested.

## Shared exchange
`✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🔁️exchange/🕸️graph` (crate `semio-s-artifact-stdio-exchange-graph`, workspace `🧿️semio`): stdio semio graph snapshot plus document attributes; GraphML over stdio xml, tables over the table exchange, svg/pdf/png over the drawing subset. Tests in `🧪️tests/🔬️unit` (round trips; oracles quick-xml, csv, calamine, lopdf, png, resvg).

Build log: local `repo capacity run … repo cargo … test -p semio-s-artifact-stdio-exchange-graph --lib` exit 2: not enough free memory on this Mac. `Cargo.lock` of `🧿️semio` lacks the crate; lock refresh requested ("manifests ready"). Next: run on the fleet after the refresh.

## Per artifact (finish in this order)
| Artifact | Adapter + editor commands | Format leaves | Mesh matrix | Compiled / tested |
|---|---|---|---|---|
| wires | written | written | complete | no / no |
| flow | written | written | complete (11 of 11) | no / no |
| jack | partial (adapter started, agent stopped) | missing | open | no / no |
| rewriting | missing or partial | missing | open | no / no |
| dag | partial or missing (agent cut off by usage limit) | missing | open | no / no |

## Target cells (same for all five)
json, txt, GraphML(xml) import and export; node/edge tables as csv and xlsx export; svg, pdf, png export.
n/a: import from csv, xlsx, svg, pdf, png (a table or drawing does not determine the graph with ports and document attributes).

## Known limits
- The older json/txt leaves of composed artifacts serialize only the child handle. The editor commands and the new leaves carry the full graph.
- csv holds one table: the leaf writes nodes, `serialize_edge_bytes` and the editor write edges.
- wires: import replaces the board only; identity layer and kind catalogues stay (no mutation exists), with a notice. File name is always `wires…`.
- flow: import refused above 256 changes or 2 MiB.

## Open after compile
Third-party check per artifact, `🟦️.ts` counterparts of the new leaves (none written), kinds constants for jack, rewriting, dag.
