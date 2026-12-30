# IFC4 / IFC2X3 Tag text feasibility

Read-only audit of current ordinary source and pinned EXPRESS catalogs. No Tag implementation or browser test was performed.

## Schema findings

Both pinned editions declare three distinct attributes named Tag:

- IFC4 catalog IFC4.exp:5398–5425 and IFC2X3_TC1.exp:4286–4313: IfcElement.Tag is OPTIONAL IfcIdentifier.
- IFC4:10419–10435 and IFC2X3:8072–8085: IfcTypeProduct.Tag is OPTIONAL IfcLabel.
- IFC4:7962–7968 and IFC2X3:6171–6177: IfcProxy.Tag is OPTIONAL IfcLabel; IfcProxy is an IfcProduct sibling, not IfcElement.

IFC4 defines IfcIdentifier and IfcLabel as STRING(255) at 173 and 197. The pinned IFC2X3 definitions at 149 and 173 are unbounded STRING. Thus an IFC4 255-code-point check must not silently become an IFC2X3 schema rule. Both still need the existing Part 21 encoded payload budget and malformed Unicode checks in the actual worker/export path.

A bounded full-text search of each pinned EXPRESS file for the Tag identifier found only these three declarations (and the unrelated IFC4 enumeration member TAG). The immediate IfcElement definitions have no WHERE section; the IfcTypeProduct WHERE predicates concern related product types, not Tag, and IfcProxy WR1 concerns Name. No Tag-dependent clear prohibition was found in the pinned schema text. This is not a full external MVD or application-specific rule proof; any additional model-view or project validation remains outside this finding.

## Actual current seams

The IFC4 owner at 4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts:19–25 and IFC2X3 owner at 🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts:19–25 resolve a unique simple occurrence, declared field and value at a revision, then emit sparse reversible events. Their current field unions and declarations are strictly Name, Description and ObjectType. A Tag edit requires its own field identity and proper declaration/domain check, not an ObjectType alias. IFC4 resolution enforces STRING(255); 2X3 maintains its different string domain.

The shared prototype edition.ts:10–20 and edition-worker.ts:24–32,55–69,82–102,112–117,136–157,169–192,200–206,237–247 explicitly enumerate fields in preview, command, identity, replay and sparse source export; each must carry Tag consistently. draft-replay.ts and app selection/ack/undo/redo/UI also require the same field identity. Adding only a visible field or owner setter would cause lost replay or misclassified export. Existing source-byte preservation and independent WebIFC conventions are documented by ifc-earlier-edition-byte-preserving-edits.md; ensure the separate ongoing initial decode work is coordinated rather than duplicated.

## Narrow first slice and fixture

Start with simple, non-complex IfcElement occurrences only in each edition, requiring exactly one inherited nonderived OPTIONAL Tag declared as IfcIdentifier, a current string or unset slot, unique entity identity, captured revision and supported STEP encoding. Allow explicit clear to unset only for this proven declaration. Refuse IfcProxy, IfcTypeProduct, non-elements, ambiguous/complex records and malformed slots in this first slice; these are separate valid schema domains, not assertions that their Tag is forbidden.

Existing ifc-earlier-description-cases.json provides independently exercised source fixtures: IFC4 IfcBuildingElementProxy #30 and IFC2X3 IfcWall #17. Their ordinary records have inherited Tag unset in zero-based argument slot 7. A neutral case should replace only that exact unset with an escaped Unicode Tag, clear it again, assert no other source bytes change, and test revision-stale rejection, mixed Name/Description/Tag history, undo/redo and draft replay. Add a nonempty-to-unset case, IFC4 255/256-code-point boundary, IFC2X3 256-character positive and exchange-encoded length boundary, invalid surrogate, unrelated product and actual IfcProxy/type refusal, plus complex record refusal. Require pinned WebIFC to compare the single target Tag and all other decoded records and geometry, and verify exact original/changed bytes from the real worker and browser before release. This is a recommended test plan, not completed proof.
