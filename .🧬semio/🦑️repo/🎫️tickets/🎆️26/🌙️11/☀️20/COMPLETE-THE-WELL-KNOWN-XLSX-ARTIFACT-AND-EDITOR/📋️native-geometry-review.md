# Native Geometry Review

The staged `packet-row-layout.rs:62–83` accepts any public `CellsStep` and valid `IssuedCells`, checking ordinal and total but not whether that event was issued by the exact `PacketCellsCursor`. A caller can forge widths or completion and seal a row layout; array coverage then treats it as authoritative. Bind row-end and completion evidence to the issuing cursor and sequence, or encapsulate ingress in a single owner that moves the exact cursor events and prevents arbitrary construction. Pointer/length identity alone also depends on the surrounding owner keeping original bytes immutable across turns.

`PacketArrayCoverage::default` zeroes a fixed `[u64; 256]` bitmap (2,048 bytes for `MAX_CELLS = 16,384`) before its individual `begin_demand`; its owning construction must include that full inline frame copy/capacity and initialization Work. `begin_demand` alone does not price this birth.

For exact cold decoder error precedence, orchestration must validate all array metadata first, then decode all cells and check their total, then validate array containment and overlap in array order. Within each array, each row’s containment check precedes that row’s overlap check (`📋️clipboard/🦀️.rs:681–715`). The two geometry files alone do not prove the surrounding orchestration order. No native test was started.
