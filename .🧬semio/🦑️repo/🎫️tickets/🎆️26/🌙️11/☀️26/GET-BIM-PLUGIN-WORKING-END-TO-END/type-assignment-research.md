# Deferred Type Assignment

The first six IFC4 relationships, #4136–4141, assign the six wall types in graph type order. The first is type #248 and products #503, #529, #553 and #572. The warm emitter derives the relationship GUID key from `wall-type:` followed by the authored type key.

Relationships #4161–4167 assign seven hosted component family types. The following relationship, #4168, assigns a separate cable tray type to a cable carrier segment. Component GUID keys use `component-type:` plus the authored family key.

Ticket-private wall cohort and compact component-family proofs passed rustfmt parsing. Neither has been type-checked or exercised in the fixture. The seven component cohorts and the cable tray, as well as all six wall cohorts, were independently checked against the captured IFC using IfcOpenShell.

## Cable tray assignment

The staged tray receiver follows the completed component type frontier, verifies the source-scoped type owner and its bound product, compares the paid authoring key against the graph type tag one byte per turn, and selects the corresponding sealed containment occurrence. The relationship key uses the `mep-type:` prefix plus the source-derived type key. The current scope admits exactly one authored tray. Fixture owners for the tray source, authoring state and type are retained until the final retirement block. The receiver and source adapter passed rustfmt parsing but have not been type-checked or fixture-run.

## Independent full inventory oracle

`verify-house-type-assignment-inventory.py` uses IfcOpenShell to check all 33 relationships, the exact baseline relationship and type/product IDs, each IFC class and source tag, ordered membership, and the final tray relation GUID. The second capture is compared by relationship, type and member GUIDs, class and tag, so the comparison also works when IFC row numbers move. Both historical Family House captures passed in run `20261213T065750038Z-40678-x19clc`: all relationships were #4136–4168 and no row IDs differed. The script accepts two or more IFC paths as positional arguments; its first input must match the captured reference IDs.
