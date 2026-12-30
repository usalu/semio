# glTF snapshot Draco dependency

Native11 compiles the snapshot crate, which includes the shared IO module importing Draco. The snapshot manifest lacked the workspace dependency, despite the workspace declaring its owning crate. Python tomllib red receipt 20261227T105700576Z-46715-rks23h and green receipt 20261227T105717801Z-47449-yrsdxs establish the manifest and workspace owner correspondence. The added edge was recorded by 20261227T105707897Z-47057-hq6abe. No compiler was run here.

The read-only workspace lock scan 20261227T105726197Z-47813-8y68uk observed the following authored locks; false means neither Draco package nor dependency edge exists and therefore requires full Cargo resolution. No lockfiles were changed by this work.

```text
./✏️s/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🧑‍💻dev/🧩️composition/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🧱️block/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🌀️procedural/🏭️bridge/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🧩️puzzle/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock draco_package=False snapshot_edge=False
./✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.lock draco_package=True snapshot_edge=True
./✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock draco_package=False snapshot_edge=False
./🌎️hub/Cargo.lock draco_package=True snapshot_edge=True
```
