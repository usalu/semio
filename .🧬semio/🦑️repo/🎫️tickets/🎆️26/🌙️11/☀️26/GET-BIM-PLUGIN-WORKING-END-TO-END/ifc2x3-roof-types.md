# IFC2X3 Roof Type Continuation

Warm IFC2X3 export uses IFCBUILDINGELEMENTPROXYTYPE with ElementType RoofType and predefined type USERDEFINED; IFC4 uses IFCROOFTYPE with NOTDEFINED. This applies to type roots and is separate from roof occurrence geometry. The source-keyed GUID prefix follows the emitted entity name. A staged root donor adds an isolated IFC2X3 proxy variant and stages ElementType as a string.

House sorted roof types are rt-flat (m-membrane 0.01 Membrane; m-insulation 0.2 Insulation; m-timber 0.18 Structure) and rt-pitched (m-tile 0.04 Finish; m-timber 0.05 Substrate; m-membrane 0.002 Membrane; m-insulation 0.24 Insulation; m-plaster 0.016 Finish). No authored roof property sets are present. From final ceiling layer set 246, the warm recipe predicts roof type layer-set frontiers 253 and 262.

The ticket-private occurrence sources and fixture splice are staged and rustfmt-parsed only. No compiler, paid run or independent schema validation has been performed. The staged roof modules retain family-specific typed readers; consolidating slab, ceiling and roof material readers requires an explicit common scope and source projection, preserving per-turn work charges and predecessor receipts across all three families. This refactor remains outstanding.
