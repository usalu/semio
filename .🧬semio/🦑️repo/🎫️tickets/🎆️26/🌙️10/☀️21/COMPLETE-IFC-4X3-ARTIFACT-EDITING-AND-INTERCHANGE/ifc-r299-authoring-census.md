# R299 retained-model authoring census

## Priority: explicitly selected IFC4 type Reference

Retained IFC4 `🏷️psets.ifc` has SHA-256 `0fc7870a8c2a9a7883836b3e7445c1a11fe0d8c9f12dccce617754c7341d7e78`. IfcWindowType #169 owns Pset_WindowCommon #168 through HasPropertySets; the set owns IfcPropertySingleValue #166, `Reference = IFCLABEL('W-120')`, with unset property unit. Independent WebIFC 0.0.81 found only #168 references #166 and only #169 references #168. Type relation #901 assigns #169 to windows #437, #467 and #488. Actual current owner queries return the row as type-owned and read-only both when selecting #169 and when inspecting #437. Reproducible `ifc-type-property-census.ts`, receipt `20261230T023843876Z-38136-ppu0qx`.

A useful narrow action is changing that type Reference, e.g. `W-120` → `W-121`, as an explicit edit of selected type #169. The expected native diff is only #166 NominalValue slot 2; type, property set and all occurrences remain unchanged. The UI must identify the type scope and disclose that inherited views of all three occurrences reflect the same type value. It must not silently turn an occurrence-row edit into a type-wide edit. A new owner proof must bind type selection, one HasPropertySets edge and exclusive set/property ownership, source and revision, existing label domain and exact token history; changes in ownership or any unproved consumers should refuse. Existing type and occurrence property queries deliberately mark these rows read-only (`earlier_property_query.ts`, `earlier-property-panel.ts`), and the current occurrence-only command requires an IfcRelDefinesByProperties relationship, so this is not already writable.

The bounded scan of retained IFC4 files found at least 25 similar exclusively referenced type property sets, including window and door authoring rows (`20261230T023731473Z-35283-lgzi0j`); this was a candidate-discovery scan with output capped at 25 sets, not a population-wide count. Only the #169/#168/#166 witness above received independent graph verification. The local official IFC4.3 property scan found 23 private length rows, already within the existing IFC4.3 real scalar path; its remaining sampled measures lacked a simple direct occurrence ownership witness (`20261230T023706881Z-34308-re5fvx`).

## Rejected geometry shortcut

Official `beam-varying-profiles.ifc` beam #307 uses direct extrusion #319 with circle-hollow profile #300 (radius 109.55 mm, wall 6.3 mm). However #300 is also referenced by material profile #301 and type #305 through material profile set #303; #307 itself is typed and material-associated. A naive outer-radius edit would alter type/material semantics as well as geometry, so it is not the requested straightforward private owner slice. It needs a separately designed type-wide transaction or an explicit private fork, not a silent one-slot edit.

This audit is read-only. No ordinary source or registered tests were modified.
