# CAD boundary representation in the Artifact tree

The Artifact tree previously exposed an object’s authored primitive slots. The composed pane carries the authoritative B-rep snapshot and the labelled tessellation under the same geometry handle. The tree now borrows that pane-local snapshot.

An object with owned topology has an expandable **Boundary representation** branch. Its canonical inventories cover solids, shells, faces, loops, coedges, edges and vertices when present. Its incidence hierarchy exposes outer and void shells, oriented faces and edges, outer and inner loops, start and end vertices, and the explicit coedge edge, loop and neighbouring coedge references. Neighbour links terminate as reference rows so cyclic coedge graphs remain finite. Independent inventories keep open, loose and isolated entities reachable. Existing primitive rows remain available as siblings.

Existing tree-window grants bound materialization to the requested slices. Closed branches only report counts. Reference lookup is lazy per traversed kind and uses the snapshot’s IDs. Canonical component rows in visible unlocked objects share the viewport’s current registered CAD selection identity. A unique mesh label supplies its actual rendered index, and the shared component-source producer supplies the same handle and revision signatures as the viewport. The fixture deliberately gives mesh groups an order that differs from topology order. Contextual incidence rows remain separately navigable, including repeated uses of the same edge with opposite orientation. Leaf keys include the owning object and directed occurrence path because the renderer identifies an unwindowed leaf by its raw row key.

## Verification

- Locked offline CAD workspace metadata reported the panels package and direct B-rep dependency in run `20261228T020629717Z-86951-3eiz6b`. The updated panels stanzas in the CAD workspace and Hub locks name an already resolved package.
- The language-neutral `topology.json` supplies canonical inventory, nested traversal, duplicate edge uses, German inventory names and exact authored mesh identity. The independent Three.js and Node SHA-256 oracle passed both tests with 21 assertions in `20261228T020522236Z-83778-uywz37`.
- The focused guest-side native regression `artifact_projects_owned_brep_topology` uses live tree builders and an owned B-rep. It verifies lazy collapse, a one-row viewport window, exact traversal, direction and canonical component IDs. The package requires a native editor build. The current constrained host did not admit a 512 MB formatter and the queued formatter was cancelled. No native test has been launched.
- The packed browser witness `cad-brep-artifact-browser.mjs` parses with Bun. It pins the manifest and top-level page before serving the private stage, creates a Box with public trusted input, opens the Artifact branch by keyboard, walks the topology and matches one canonical Face to the actual packed mesh reference and row selection. It awaits a packed release with the new guest.

Run the focused guest regression from the repo root when an admitted native lane is free.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline --locked   --manifest-path './✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml'   -p semio-s-artifact-cad-cad-editor --test cad_editor_panes artifact_projects_owned_brep_topology
```

Set `CAD_EXPECTED_RELEASE`, `CAD_EXPECTED_INDEX_SHA256` and `CAD_EXPECTED_PACKED_SHA256` to the exact candidate’s release ID, `index.html` SHA-256 and `semio-site.json` SHA-256, respectively. Then run the witness with the site root while Chrome is idle.

```sh
repo capacity run --memory=2000 -- repo tools exec bun -- run   './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/cad-brep-artifact-browser.mjs'   "$CAD_PRIVATE_SITE"
```
