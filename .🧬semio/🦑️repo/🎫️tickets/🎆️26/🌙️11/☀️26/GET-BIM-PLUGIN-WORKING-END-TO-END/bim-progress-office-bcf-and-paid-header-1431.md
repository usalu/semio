# BIM progress at 14:31 UTC, December 13

## Office and House BCF selection

The paid BCF scan previously accepted walls and stairs. The authored Office issue selects `bm-0-x-A1`, which the retained IFC4 export emits as `IfcBeam`, so that filter would omit the selection. The staged lookup handles additional tagged IFC4 element families and reads the actual GlobalId from the matching row in the same graph. It retains the scan cursor under the caller's grant and continues to reject ambiguous tags. A Rust fixture covers the Office beam and excludes a non-element project row. It has passed source parsing and has not run.

IfcOpenShell independently confirmed all four authored House and Office selection and isolation keys against the two pinned IFC4 captures, including `bm-0-x-A1` with GlobalId `2f1e9_XyC9RpueGcMHlcu2`. It also verified the Tag position and GUID lookup for the captured selections. The independent test confirmed that the staged filter covers all 26 tagged IFC4 element families found in those exports. The fresh editor acceptance still needs to emit and compare IFC and BCF from the same run.

## Paid export and importer

The mounted IFC effort now has a staged resumable owner for all three Part21 header records. Its fixture covers exact equality to the warm IFC4 header, denied transfer, duplicate transfer and retirement of complete and partial owners. The normal cold job still needs the source-ordered writer traversal and a successful same-graph finalization receipt. The retained graph shows that the first two authoring groups after the final opening are Column and Beam phase, followed by four Slab groups, each bearing a thermal marker. [Header evidence](ifc-original-header-prerequisite-stage.md)

IFC2X3 ordinal 5 continued from the curved-wall usage frontier through the four outline points, profile, placement, extrusion, axis, shape, product and material usage. The underlying straight-wall source is reusable, and the mounted production continuation remains in progress. [Spatial export evidence](ifc2x3-spatial-frontier.md)

Stdio now stages an original-order paged row lookup that scans one row per paid turn and returns the first matching ID or confirmed absence. The selected owner must stay stable until the lookup completes. The registered snapshot representation and its consumers still need migration before using it. [Stdio evidence](part21-paged-lexical-audit.md)

## Candidate and verified wait

- Canonical `bim-canonical-1431.json` SHA `af4cdc445d670c53105d05d129b9675d04d78b4c594f997b095cb0e1d37bfc39` contains 385 ordered stages and 581 composed files. Source verification passed.
- Locked inventory `d2b49922b45345e33b79e46014f915bdc896f1fb752596383ebf49453dba9a6b` passed guarded linkage across 583 inputs in `20261213T143135345Z-71519-cyjby7`. All product changes were kept in the ticket stage.
- At 14:30 the live Cargo request on the earlier candidate had waited 3,504 seconds for 2,898 MiB. Repo reported 234 MiB of headroom and no grants. Both acceptance snapshot leases were still held. Rust compilation, deployment and end-to-end acceptance remain pending.
