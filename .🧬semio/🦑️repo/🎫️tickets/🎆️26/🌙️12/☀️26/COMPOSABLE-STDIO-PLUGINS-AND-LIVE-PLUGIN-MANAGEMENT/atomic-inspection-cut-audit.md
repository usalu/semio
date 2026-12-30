# Atomic inspection source cut

Browser producer 20261229T143602628Z-37873-zsihcz failed source admission on inspection from snapshot ece019d785f6. The retained cut atomic-group.rs SHA-256 4ac5f98ac90e7f0df88774c296d119db490c9a328639f6c9cdbf89f5562a712f declares #[path = "atomic-inspection.rs"] pub mod inspection at lines 393–394. Live atomic-group.rs SHA-256 fa2626307e5e385a2eb2b517404b955ab2de7945e6f9134402bedb03d54f54f0 no longer declares inspection.

A recursive live scan of the immediate causal folder found no missing literal path attributes; each literal external mod declaration had a corresponding existing path attribute. This does not inspect macro-generated paths or prove a fresh full build. No source was restored and no build was started.
