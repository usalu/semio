# BIM Progress, Build Capacity and Remaining Checks

December 13, 2026, 21:16 UTC

## Implemented and checked

- The private Family House IFC4 exporter now stages the four Tags, TextNote and Leader after all five Dimensions. The editor owns and retires the sequence. The paid fixture checks its final expected row, #5641, using a one-item and 64-work grant. The 2112 source verification parsed newly composed code and packed 700 files. The fixture has yet to compile or run. [Independent ordering vectors](house-post-area-authoring.vectors.json)
- The private IFC2X3 writer now stages the first Cellar Door opening through directions, placement, rectangle, extrusion, shape, opening element and void relation. IfcOpenShell agreed on the source geometry and host across two retained IFC4 exports and reparsed a separately constructed IFC2X3 projection with eight opening fields and six void fields. That projection verifies the expected structure and relationship. The staged writer still needs its complete 30-wall host census and paid fixture execution. A fixture audit also found repeated wall-ordinal blocks and is tracing the actual owners and graph order before removing any block. [Opening oracle](verify-ifc2x3-cellar-opening.py) · [Typed receipt evidence](ifc2x3-opening-axis-private-stage.md)
- The contiguous IFC4 property scalar writer now stages the authored order, binds values to the active graph and source set, and shares the paid row builder with sweep properties. I placed schema translation in the model crate and kept the lower writer on its own scalar types. The separate property candidate passed source verification in `20261213T211559832Z-95036-k8ig30`. A one-item fixture covers the Front Door Boolean and Label using the independent historical vectors. Rooted property set and relation integration is underway. [Authored property vectors](house-explicit-ifc-property-sets.vectors.json)
- A source-ordered wall GUID registry, same-graph freeze transfer, artifact custody, and stepped lookup passed private source verification. The BCF consumer and other authored families remain open. [GUID custody](house-ifc4-guid-map-custody.md)

## Build and resources

The 700-file 2119 package passed guarded build-route linkage in `20261213T211456367Z-94623-7rjebi`. The previous launcher rejected a changed image-budget preimage. I verified the exact live change that preserves the free-space clamp when volume size is unknown, added checks for that case and for zero size, and reran the linker against two pinned live inputs. The revised launcher passed without materializing toolchain changes or editing shared product files.

Native Cargo is still waiting on the same live request (PID 87772) for the earlier 696-file 2050 package. At the latest sample the capacity service recorded 330 MiB of effective admission headroom against 2,898 MiB requested, zero heavy grants, and about 30.3 GiB of swap in use. The three specialist agents continue annotation/property roots, IFC2X3 wall census and opening runtime integration, and GUID/BCF custody. Light source validation and the independent parser ran alongside the queued job. No extra compiler was launched. The coordinator's local publishing fence remains in effect.

## Timing

There is no reliable finish date. The next check that can change the estimate is the native compiler result. The IFC2X3 census and IFC4 property/BCF tail need paid runtime checks before a fresh acceptance run can establish the full result. The remaining acceptance still includes cold Family House and six downloads, hosted WASM, Office, Demo, same-run IFC GUID and BCF selection, installed and registered Stdio, WGPU House Plan/World/Storeys/reopen, and a complete IFC2X3 route. [Memory incident and development improvements](bim-progress-2103.md)
