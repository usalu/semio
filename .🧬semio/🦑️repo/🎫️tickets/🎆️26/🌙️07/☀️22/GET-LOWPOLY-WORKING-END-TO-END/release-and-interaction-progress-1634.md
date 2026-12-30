# Lowpoly interaction and release verification

## Component transforms

The React component preview stages detached copies per selected physical instance. Selection addresses stay in the authored vertex ID space. Staging holds the last completed group visible and does not change untouched instances sharing geometry. The staged copy validates its original draw object, position and attribute buffer versions, bound vertex IDs, retained topology inputs, and world matrix before presentation. It rejects noninvertible roots and invalid deltas.

Bounds for standard positions and morph attributes are accumulated cooperatively without filling the original geometry caches. Detached standard BufferGeometry copies above 64 KiB copy index and attribute payloads in slices of up to 64 KiB and retain Three's draw range, groups, attribute semantics, and metadata. Specialized geometries, including wide instanced edges, still use Three's clone. GPU first-use upload remains outside this CPU-side slicing. A cancelled cursor closes an unfinished copy and cannot swap it into the frame.

The React parent stages group members against one captured pivot and frame. The draft visual retention barrier holds old visuals until all same-ID replacement buffers are ready. The grouped gumball wire stays dormant. Committed handoff still needs a matching authoritative completion receipt that distinguishes changed, unchanged, and removed members. Native presentation still needs the group stage to go through its original allocated owner and GPU fence.

The broader suite found a separate pointer-routing regression. World3d's camera orbit callback already received the terrain tool's primary capture, but the routing predicate had dropped it. The predicate again refuses orbit while a tool owns the press.

## Evidence

- `20261227T162609079Z-48907-2wuya0` reproduced the terrain-tool primary capture failure in the 36-file React suite.
- `20261227T162735628Z-64042-67vw2g` reproduced 1,536 position reads in one bounds stage against a 512-position source.
- `20261227T163003911Z-87539-bs80j5` reproduced the synchronous full standard Three geometry clone on a 20,000-vertex, indexed, colored draw.
- `20261227T163119379Z-99078-q0pxlx` reproduced an accepted sample on a noninvertible root.
- `20261227T163221569Z-9243-3l6k6m` reproduced an accepted sample after its source buffer was updated in place.
- `20261227T163149581Z-3902-oeyk7x` passed 158 tests across 36 files, including pointer capture.
- `20261227T163308552Z-17034-hp26y4` passed 22 focused tests across component staging, grouped presentation, and pointer capture. Three's own clone and matrix operations serve as independent oracles. The grouped scheduler also has an independent SQLite ordering oracle.
- `20261227T163407905Z-26202-r3mxa6` passed strict leaf typechecking with installed Three declarations and the authored delta type. This is a bounded check, not a full app typecheck.
- See [React grouped preview](react-grouped-component-preview.md), [native stage ownership](group-preview-stage-implementation.md), and [domain transform implementation](multi-mesh-transform-implementation.md) for lane-specific evidence.

## Pages release

The live source and release jobs have no selected Vite output index yet. The already verified Surface Wasm receipt remains present. The Pages working copy still has the previous publication. No candidate was promoted.

The two original release requests remained live in the [capacity and ownership audit](release-capacity-1627.md). No orphaned local capacity holder was confirmed. Fleet readiness could not establish an eligible exact-tree build worker. At the subsequent local sample the governor saw 4,193 MiB available, a 3,276 MiB floor, and negative 1,192 MiB admission headroom with 35 waiting requests.

Packaged browser validation still needs the exact Lowpoly browser component, catalogue, production link, and Pages candidate. The existing accepted-route scripts and browser journey matrix are in [the earlier release report](release-and-interaction-progress-1615.md).
