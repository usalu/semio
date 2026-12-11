# Norm field evidence and native validation

## ISO 16757 symbolic geometry

The Part 5 report now checks whether each directly represented static symbol lies on the catalogue XY plane after placement. The check supports box, cylinder and sphere primitives and their unions, including nested rigid transforms. Parameter-bound symbols, references, intersections, differences, empty trees and invalid dimensions remain unverified. A one-picometre numerical tolerance accounts for rotation round-off. The geometry window displays the localised result and explanation. The editor connects root symbol dimensions and placements to the existing undoable geometry edit path. The overview lists ISO-15 alongside the other geometry topics. [ISO 16757-5:2025 §5.3](https://standards.iteh.ai/catalog/standards/iso/11cac163-1770-4de9-b913-b5642ae60766/iso-16757-5-2025)

The 16 shared cases exercise positive depth, translation out of plane, tilt, near alignment, nested placement cancellation, unions and unsupported inputs. A native harness compiled the production geometry and report functions, with lightweight stand-ins for the surrounding report types. Its results agree with the independent gl-matrix point transformations and the expected report statuses. The embedded crate tests cover the same cases through the real snapshot and report types, the English and German geometry window, and the symbolic edit mutations. Those tests still need an admitted run.

ISO-16 checks the three-element cap for explicitly declared Type 5 product and variant shapes when the representation can be counted. Eight shared cases agreed across the isolated production Rust check and SQLite. The case set and supported shape types are recorded in the [Type 5 element limit note](iso16757-type5-element-limit-2026-12-10.md).

## DIN 4108 airtightness evidence

The masonry window reveal case records whether the smooth coat preceded installation. It requires the identified detail and a source reference before issuing a timing verdict. The case is available in the shared DIN 4108 editor catalogue as DINL-04 and is traced by D-42. D-09 still tracks the broader installed airtightness scope. The native decision function and SQLite agree on six shared cases. [DIN 4108-7:2026-04 clause excerpt](https://www.baunormenlexikon.de/norm/din-4108-7/b03b5034-2a8d-4e24-ac40-4369ee2b8751)

The Annex B construction-stage case DINL-02 now reaches the existing evidence evaluator through the public catalogue and uses its own four fields. The native evidence decision and SQLite agree on nine shared pairs. Native catalogue traversal and hosted editing remain pending.

## DIN 16798 inspection

The mechanical ventilation inspection records building-use periods, control operating periods and the inspector's comparison. The report treats complete evidence as informational and incomplete evidence as unverified. VE-27 traces this assessment and VE-12 retains the broader inspection gap. Seven shared cases passed the isolated Rust decision function and independent Ajv validation. The four targeted TypeScript snapshot, mutation, diff and SQLite codec sources type-checked. Live TypeScript snapshot export and import round-tripped all three fields, and an independent SQLite query confirmed their values. Native editor and event execution remain pending. [Inspection source and implementation audit](din16798-inspection-operating-controls-source-audit.md)

## Native and hosted validation

Added the existing framework hash crate to the ISO 16757 workspace dependencies and to both affected lockfiles. Restored filesystem traversal on the three local framework package directories for 2D, Canvas and Pixels. The missing dependency and missing path errors cleared. The package limit check still flags DIN 4108 checks at 3,875 of 4,000 active lines.

Catalogue verification passed for all 15 standards, 112 bilingual sections and 984 clause trace rows. The overview exposes 33 remaining unmodelled requirement groups.

The admitted ISO Cargo check reached the actor type generation, mutation schema index and UI contract producer requests. The actor child launched and Cargo had yet to start compiling. The local Play ports 6070, 6093 and 6193 had no listening process. Full native compilation and the hosted Play browser routes remain pending. The [live producer audit](norm-live-actor-producer-audit.md) and [actor typegen diagnosis](actor-typegen-startup-diagnosis.md) record the build-path evidence.
