# IFC4 Front Door Property Editor Handoff

Baseline: private canonical 2128, SHA-256 `488b4d8f403c707d9c4373cf005195f9af631fcdc40bea7f106e1f1e3e4f4fef`; build inventory `d7c973283ec2f4dcfd300a920141c703d7e5f14837f6d3e3a7315c78b19fdf14`.

The normal editor already retains `ifc4_other_annotation_authoring`, whose completed checkpoint supplies the final Leader, and `ifc4_fill_containment`, which lends an issued occurrence only by original opening ordinal. The relevant editor continuation is `advance_issued_ifc4_other_annotation_authoring_step`, and close must retire a property owner before those predecessor owners. The private `OriginalIfcFirstDoorPropertyRun` is re-exported, but its constructor, step, checkpoint, and close are `pub(super)` and require the private `OriginalIfcAuthoredPropertySets` cursor; this is not yet a callable editor owner.

The source-bound selector required for a normal mount is missing. The completed fill roster exposes `occurrence(opening_ordinal)`; it does not select a holder from the pending authored property key. A paid selector must walk the authenticated original opening identities and compare their keys bytewise to the pending holder, then lend the matching roster occurrence after its same-graph receipt is checked. Neither the ordinal nor an IFC row ID may be guessed. The retained historical output places Cellar Door #961 and Cellar Stair Door #1171 before Front Door #1231, so a first-door emission assumption does not select the Front Door. The source property cursor additionally traverses all authored sets; skipping a non-occurrence set requires a typed accounting proof. Parent reports that the first warm occurrence set is Front Door, while the wall-type set is handled separately; the cursor must encode that distinction for arbitrary authored order.

The run binds cursor identity by its address. An editor owner cannot safely keep that cursor inline next to the run if moving the containing work state can change its address. A funded stable allocation with controlled retirement, or a real issued cursor identity independent of its address, is required. Retire the driver before the cursor and roster, with the original snapshot alive. The pending cursor must not be blindly acknowledged merely to reach the expected set.

Static prerequisite: in `OriginalIfcFillContainment::new`, the struct literal omits required field `operation`, although `check` validates it. Initialize it from `cx.operation().0`.

No editor branch or fixture is staged: the selector and stable cursor ownership are required to make the Front Door loan authentic. No Cargo or runtime execution was performed; this is source and retained-output evidence only.

## Staged continuation

The private `OriginalIfcDoorPropertyPublication` now owns the cursor and selects a Door by comparing the pending holder key against original opening keys a byte at a time. Its child and cursor remain encapsulated within the same movable owner, so cursor address is not used as identity. The lower writer rechecks the issued occurrence against the same graph and source key. The owner refuses unsupported pending holders rather than discarding them. A separate cancellation-retirement correction keeps cleanup available after cancellation.

The editor continuation and independent funded House fixture are staged; the fixture expects set #5645 and relation #5646 after Leader #5641. The root fixture must be rebased over the pending module re-export. Source verifier run `20261213T213225656Z-1157-jc7me0` passed syntax and overlay checks only; it is not a typecheck or runtime test.

Correction: ModelSnapshot uses RetainedOrderedMap fixed-page get_index, which performs constant-time ordinal access. Keyed property-map lookups still need bounded comparisons.
