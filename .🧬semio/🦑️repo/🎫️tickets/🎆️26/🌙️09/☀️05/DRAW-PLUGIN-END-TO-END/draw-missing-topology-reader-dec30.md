# Missing topology reader

The scene BRep module imports `readTopology` from `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.cjs`. The exact resolved file and parent directory are absent. A search of the authored framework tree found no `topology.cjs`; searching framework modules for `readTopology` found only the import and call in `🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts` lines 1 and 104. The call consumes validated vertices, curves3 and edges and checks edge endpoints against analytic geometry. Nearby solid-exchange codecs and topology implementations are Rust, not a directly linkable JS implementation; no active owner or safe redirect was established. No stub, build, source edit, or unrelated artifact adoption was attempted.


At the later check, the reader and its unit-cube and unit-cylinder fixtures were present at the exact import path. A light Bun invocation imported the real scene `decodePayload` module and decoded both fixtures successfully: cube 12 edges, cylinder 3 edges (`20261230T054519248Z-84518-jzywf5`). This proves the live source linkage and these fixture paths, not mounted Canvas behavior.
