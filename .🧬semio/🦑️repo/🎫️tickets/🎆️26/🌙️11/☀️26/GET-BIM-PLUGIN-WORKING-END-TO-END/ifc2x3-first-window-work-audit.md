# IFC2X3 first window root work audit

The staged first window root has a definite transitive 64-work stall after all prerequisite receipts are populated. Explicit work charges, before any enclosing prefix or caller work:

- Width receipt: 3. Size source 3+1, size receipt adds 12 = 16. Panes source adds 1 and panes receipt adds 3 = 20.
- Material receipt repeats width 3 plus its source 1 = 4. Details source is panes 20 + material 4 + 1 = 25; details receipt adds 15 = 40.
- Root source repeats details 40 + owner-history receipt 12 + ordinal qualification 2 + extra receipt 1 = 55.
- Authoring receipt adds 14 = 69; final root receipt adds ordinal 1 + row validation 16 = 72. Both return pending forever under a 64-unit maximum even with no other work in the turn. Root step starts with 55 plus its own ordinal unit, leaving at most 8 for donor work and carrying an additional potential stall. Split qualification into source-bound retained proofs across turns; repeatedly calling the entire chain cannot succeed under this grant.

IfcOpenShell 0.8.4 IFC2X3 schema independently confirms the 12 IfcWindowStyle fields: GlobalId, OwnerHistory, Name, Description, ApplicableOccurrence, HasPropertySets, RepresentationMaps, Tag, ConstructionType, OperationType, ParameterTakesPrecedence, Sizeable. NOTDEFINED, NOTDEFINED, .F., .T. are valid respective values. Run 20261213T094902098Z-87574-nr90i7. This is static analysis and schema introspection; no product execution was run.

## Compact scope recheck

In house-ifc2x3-first-window-style-compact-delta, admission still runs the populated 55-unit qualification chain, within a 64-unit turn. The fixture prefix.inputs check uses an immutable StepContext and no explicit work charge. Once admitted, the compact scope revalidates the source authority without re-running all nested receipts: step pays 4 for scoped validation plus 1 for the ordinal and, when checking assembled property references, 11; final receipt pays 4+16. The earlier 69/72-unit repeated-replay stall is therefore removed from these paths. Actual compilation and execution remain unverified.

The House IFC2X3 fixture sets renew_each_turn(64, …) and uses a one-retained-item grant for every window turn. Its first-window admissions and steps do not include a zero-item denied-grant assertion. To prove denial and retry behavior, add a no-item turn for a phase known to require a retained mutation and assert it remains pending before proceeding with the one-item grant.

## Five-window successor review

For the fifth window, ordinal 4, explicit charges in details admission are width receipt 8, compact size receipt 18, compact panes receipt 9, compact material receipt 6 and source 5, totalling 46. Root admission is width 8, compact details receipt 21, owner 12, extra 1 and ordinal 10, totalling 52. The preceding fourth style compact receipt costs 34. Prefix inputs has no explicit work charge. These inspected calls are below 64 before any unaccounted caller work.

NextWindowWidth records its next ordinal in a retained mutation on a separate turn, then authenticates the previous completed style receipt and graph tail before one retained scope/cursor mutation. The fixture tests a denied root admission and one-item turns. No definite compile, borrow or one-item stall was found by this source-only review; it does not replace execution.
