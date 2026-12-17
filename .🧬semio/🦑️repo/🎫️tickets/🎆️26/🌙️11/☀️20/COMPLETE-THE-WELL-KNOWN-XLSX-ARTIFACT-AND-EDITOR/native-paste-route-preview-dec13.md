# Native Paste Route Preview

The packet coordinator can now walk the original clipboard geometry before handing staged values to the worksheet author. The preview uses the same incremental row and incoming-array coverage cursors as authoring. It preserves compact ordinals across empty and ragged rows and exposes incoming-array exclusions explicitly. Preview acknowledgement leaves the staged value in its slot. Ordinary authoring still requires taking the exact value before acknowledging the route.

The coordinator authenticates a preview completion only after the last route has been acknowledged under the original packet Source. Closing an abandoned pass invalidates its episode. The native geometry lends a separate preview scope, and the staged worksheet placement projects it with the same destination checks used by authoring.

The existing worksheet presence directory contains occupied physical hits and cannot supply missing destinations. A full copied coordinate directory would add memory and a second pass for every paste. The next cut will instead feed the worksheet's array exclusion cursor from the preview on demand, retaining at most one candidate coordinate until insertion has settled. A worksheet scan that finds no array can finish without starting the packet preview. Both modes can use the same staged input when normal authoring begins.

## Evidence

- `20261213T055742381Z-46004-369aae` passed two direct Rust tests. They compile the exact candidate route methods, including take-cell gating and completion authentication, against the staged JSON packet parser and depot with a modeled framework and worksheet host. A ragged clipboard with an empty row and a clipboard with incoming-array coverage both replayed identically. The tests rejected a stale episode, preview authoring, ordinary acknowledgement of a preview, premature completion and a clipped acknowledgement. After cancel and replay, authoring could still take every nonexcluded staged value.
- `20261213T055815831Z-46511-3wwow7` matched both language-neutral cases with openpyxl range membership.
- `20261213T055846274Z-46859-0h829r` installed the coordinator and native scope in the isolated FE overlay and added the preview pass to the registered coverage test. The actual native coverage test still needs a managed run. The worksheet placement adapter remains staged. The source digests and reversible preimages are in `🗑️generated/paste-route-preview/overlay-sources.json`. No shared product files were changed.
- The [translated formula handback](object-formula-handoff-dec13.md) passed five focused tests of original source, allocation identity, retirement and donation guards. The complete owner and actual swap remain unverified.

## Remaining integration

Connect preview completion and paid point insertion to the retained worksheet lease and exact original packet. Await settlement before acknowledgement and cancel the two cursors in ownership order. Route array intersections through group-aware planning so full and partial overlaps retain their canonical behavior. Verify the entire registered reserved job through mutation, save and independent reopen.
