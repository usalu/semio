# IFC4 Terminal Classification Association Inventory

The independent IfcOpenShell oracle `ifc4-classification-associations-oracle.py` reads the pinned House authored snapshot and both retained IFC captures. It checks the exact association row, reference ID, holder IDs and authored holder/system/code keys. Both captures agree:

| Row | Reference | Holder IDs | Authored keys |
|---:|---:|---|---|
| 6041 | 48 | 762 | w-g-south / cs-din-276 / 331 |
| 6042 | 51 | 1231, 1354 | o-g-entry, o-g-living / cs-din-276 / 334 |
| 6043 | 54 | 776 | w-g-spine / cs-din-276 / 341 |
| 6044 | 59 | 1930 | sl-g / cs-din-276 / 351 |
| 6045 | 61 | 1979 | rf-main / cs-din-276 / 361 |
| 6046 | 72 | 2070 | sr-main / cs-omniclass-23 / 23-17 23 17 |
| 6047 | 76 | 762 | w-g-south / cs-uniclass / EF_25_10 |
| 6048 | 77 | 272 | wt-ext-37 / cs-uniclass / EF_25_10_25 |

Oracle output `🗑️generated/ifc4-classification-association-authored-oracle.json` SHA-256 `04db5979cf99739852b6689569c7dab0f50002086ad83c10be21c4440ce8008e`; snapshot SHA-256 `739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b`. The output records both source capture hashes. The independent Python check passed with the ticket's IfcOpenShell environment.

A private unmounted Rust source-enumeration donor is `🗑️generated/ifc4-classification-assignment-source.rs.in`, SHA-256 `1972826ebad2aff1ab86bec547935061ad729e7eb393df43860cf8c310e28f13`. `OriginalClassificationAssignments` scopes lease, revision, operation, generation and parent; it indexes source-ordered retained classification maps without copying keys, latches one assignment for replay, requires a separately funded acknowledgement, and advances empty holder sets one at a time. `get_index` uses direct paged ordinal access and follows the same order as `iter`. Rustfmt parsed the donor; it has not been type-checked or funded-run.

This is enumeration only. Its acknowledgement is not proof of graph publication and the donor must not be mounted as a terminal association inventory. Warm `data::emit_classifications` first resolves authored holders (elements and types) and references, can skip missing holder/system, can add a missing-code reference, groups holders by actual reference IFC ID, and emits groups in ascending reference-ID order. The existing original classification bootstrap in `🧰️writer/🦀️.rs` retains reference IDs inside private classification cursors and currently restricts its remaining inventory to three systems; no general source-key-to-same-graph reference receipt was found. Completion needs paid bytewise system/code matching against that typed original reference inventory, same-graph source-backed holder receipts including openings and types, warm skip/missing-reference behavior, bounded sorted grouping preserving holder source order, authenticated relation publication and a terminal receipt. Unsupported cases must fail closed until those proofs exist.


## Source-to-reference prerequisite, 1507

Private delta `house-ifc4-classification-reference-lookup-one-1507-delta` is pinned `ac3109aae424ea3c63592aa8338f4dea38eabc99180c6b54fad03153010f6006` on canonical 1507 (`56eba8e524160dd33e4e75cfe2cf39f28ae041d12d19396d1d5f6b098e7b7a8a`). The lookup borrows the pending authored assignment, validates the completed original classification bootstrap and same graph, and compares one byte per paid turn without copying catalog keys. It yields an opaque reference receipt, `MissingSystem`, or `MissingCode`; the latter two still need warm-equivalent skip/new-reference handling. Its receipt rechecks the current source coordinates and original graph slot. The House fixture exercises denied admission, distinct-source refusal, found/replay and one-item retirement. The private source verifier parsed four Rust files; no compile or funded run was performed.

The cross-crate `IfcClassificationAssignmentSource` is a public borrower contract rather than compiler-sealed. The staged concrete borrower is source-scoped, but arbitrary third-party implementations could fabricate a borrow, so the proof must remain private until the trusted boundary is explicitly established. The lightweight `ifc4-classification-lookup-model.mjs` passed seven cases covering denied admission, found, prefix mismatch, absent system/code and UTF-8. It models the algorithm and does not execute the Rust owner. The existing final association grouper and terminal publication remain unstaged.


## Typed holders and captured subset, 1510

The typed wall-type holder compares one authored holder-key byte per turn against the completed same-graph wall-type inventory; the staged House fixture selects `wt-ext-37`, whose independently checked warm ID is #272. The product holder authenticates a retained `IfcContainmentOccurrence`, compares its original authored key bytewise, and supports wall, slab, roof, stair, door and window families. IfcOpenShell confirms the two `o-g-entry` / `o-g-living` classification holders are #1231 `IfcDoor` and #1354 `IfcWindow`; these are the fill products, not `IfcOpeningElement` rows. The packed `fill_containment` indexes are 11 and 15 because authored opening ordinal 15 is a void. The staged fixture checks both correct holders and cross-mismatched products.

A writer-private ledger captures only matching opaque reference and holder receipts while their assignment is pending, then stably sorts the captured subset by reference ID. It does not prove source coverage or publish relation rows. The seven-stage 1510 extension passed the native verifier in run `20261213T152115268Z-88251-dxe5kq` (13 parses); no compile or funded run. Coverage including skipped/missing assignments, warm missing-code behavior, complete grouping and publication remain pending. The previously drafted opening-element-specific source is not part of this chain.


## Missing-system omission proof

Private delta `house-ifc4-classification-missing-system-omission-1510-delta` is pinned `168af8d069cd0c83fcc9de356945405513848f055f0fe69f7f09c9fe75f5af53`, based on classification source object `bfcce08638e6ae4d43148416b52d6b94265324ed96a3be560254f60edc7c4f33`. A completed missing-system lookup can issue an opaque omission only while the matching pending assignment and a typed same-graph wall-type or contained-product holder receipt are authenticated. An existing reference is rejected, and missing code is explicitly refused because warm export must first create an additional reference. The omission can be checked for custody under the same source and graph. The source chain passed native staging verification in run `20261213T152451137Z-89082-2djsiy` (11 parses); no compile or funded run. No absent-holder omission is claimed: a single mismatched holder is insufficient, and an exhaustive source-bound holder inventory is still required.
