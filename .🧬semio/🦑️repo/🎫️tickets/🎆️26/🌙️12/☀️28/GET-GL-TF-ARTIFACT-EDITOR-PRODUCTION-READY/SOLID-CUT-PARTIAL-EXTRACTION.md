# Solid-cut separation extraction

Read-only inspection, no repair or build. Current 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🔪️solid-cut/🧩️placed/🟦️.ts:25 imports proveAssemblySeparation and proveSeparatedAssemblyParts from separation.ts; calls occur at lines 766–767 and 786–787. Current separation.ts exports only proveStandaloneSeparation. A search of current 🖱️ui TypeScript found no definitions of the missing names elsewhere.

The first proof determines whether the original exact assembly is safely preserved when all cutters' bounds are disjoint; the second returns retained assembly parts for a partial native cut and is subsequently checked against actual body nodes and instance objects. They cannot be replaced with unconditional results without changing native separation and ownership semantics.

Read-only git via repo tools reports separation.ts absent from HEAD; HEAD's placed/🟦️.ts contains neither missing name nor exactAssembly. Frozen source cut 6d20c4ea3c82 likewise lacks separation.ts and its placed entry contains neither name. These earlier sources predate the current assembly extraction, so they do not supply a faithful implementation. Other examined frozen paths were absent. This is consistent with in-flight/partial peer extraction; it is not proof no definition exists outside the searched source set. Await the owning implementation rather than guess or alter unrelated solid-cut behavior.

## Assembly ownership follow-up

A search of ticket Markdown for the two proof exports found no separate owning ticket or authoritative implementation. Blocker `g1-m10-1127` is accepted against this release ticket. The live separation module still exports neither method.

The whole-assembly decision at `placed/🟦️.ts:764–767` requires proof that every actual assembly solid is separate from all admitted cutters. The partial decision at lines 786–800 requires proof for each retained body and a stable mapping to its source node and mesh object; `assemblyBodyNodes` at lines 338–350 checks unique nodes and exact body ownership. The standalone proof verifies a single analytic stock and its admitted source snapshots around an asynchronous native proof; it does not establish assembly-part ownership or prove all component solids. Bounds alone are only a candidate filter. Unconditionally preserving the assembly or retaining bodies on bounds alone could skip real cuts, while an unconditional negative does not implement the required native-preservation behavior. No trustworthy replacement was found.

Both assembly-proof exports appeared in the shared worktree by 06:47 UTC. The canonical React linker resolved 2,640 modules without diagnostics, and the renderer suites that previously failed to load ran within a batch of 33 passing tests and 1,244 assertions. The repository blocker was resolved at the linkage boundary. Packed browser execution remains pending. See runs `20270101T064742496Z-46018-5hjktz` and `20270101T064742460Z-46032-mr76c0`.
