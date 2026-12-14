# House Component Quantities and IFC2X3 Ceiling Types

December 13, 2026, 09:26 UTC

## IFC4 component quantities

- The private House fixture now stages all 12 authored component quantity groups, rows #4897–4956. One paid cuboid cursor serves Basin, both beds, four chairs, kitchen casework, two lamps, table and WC. It accumulates the family volume in local mesh order and the plan footprint from the local family bounds. The warm IFC writer uses that same family volume for both GrossVolume and NetVolume. A source audit found the initial staged net-volume calculation followed the separate world-mesh takeoff. The final change removed that divergence and added a bit-equality assertion for each occurrence. The single-Basin prototype has been replaced by the shared cursor. Each capture uses the original scoped cuboid family and a sealed hosted or free placement and retains a compact proof for the later writer.
- The writer requires the actual containment receipt and authored order and uses the component tag in the rooted quantity key. The fixture checks the three quantities, denied retained work, ordered publication and replay for every occurrence. IfcOpenShell comparison of both retained captures and an independent GUID calculation matched all 24 component quantity-set and relation IDs. That is historical output evidence. Actual execution of the new Rust cursor and its full nested work costs remain unverified. [Component source and capture anchors](component-quantity-source.md) · [Component vectors and GUID evidence](house-component-tray-quantities.md)
- The emitted tray group is now staged through #4962 with length 2.5 m, cross-section area 0.005 m² and gross/net volume 0.0125 m³ each. The source follows the actual IFC emitter, which uses section area times length for both volume fields. The next groups are twelve resolved spaces. [Tray and space source evidence](tray-and-space-quantity-source.md)

## IFC2X3 ceiling type inventory

The same typed graph advances from the retained final slab through both authored ceiling types. Acoustic Ceiling 6.3, `cet-acoustic-62`, has two material layers and expected layer-set frontier #241. Suspended Board Ceiling 1.3, `cet-board-125`, has one layer and expected frontier #246. Each occurrence owns its layer-functions property, paid extra-property lookup, authoring set, covering type, material lookups and layer set. The fixture uses one fresh graph, includes a final sealed replay and retires the cohort in reverse order. The earlier #236 scaffold is retained in the private history and its property is emitted by the complete occurrence. The next type family is roofs. [Ceiling source and expected row shape](ifc2x3-ceiling-types.md)

## Runtime and source custody

The fleet still showed zero ready workers. Local light diagnostics reported 474 MiB admissible headroom, against 1,664 MiB required by one Cargo job, with 29,838 MiB used swap and no grants or waiters. All seven private hard-swap truth cases pass. The normal admission command remains blocked by the missing sampler export. Current light source work preserves the four already-divergent checkout preimages. The fenced host made no writes to the shared product checkout and did not restart the old daemon. [Capacity and dependency audit](capacity-link-convergence-0916.md) · [Previous source index and acceptance scope](bim-house-ramp-and-ifc2x3-slab-inventory-0920.md)

End-to-end acceptance remains open across the current Rust compile and paid House replay, normal editor, fresh hosted/WASM House and all six downloads, same-run IFC to BCF selection, Office, Demo edit/camera/reopen, installed and registered Stdio, WGPU House Plan/World/Storeys/reopen, and complete IFC2X3.

## Verified source index

The [private source index](🗑️generated/bim-canonical-0930.json) records 120 ordered deltas, 210 changed paths and 451 composed paths. Source hashing and Rust syntax checks accepted it in run `20261213T092954478Z-81434-h5upk8`. Its SHA-256 is `b467c11c690fc527df85b14543b231621a226849edf6728778f72ebebbce776c`. Both acceptance snapshots were present with their exact live holder at 09:26 UTC. The complete Rust build and runtime matrix are pending.
