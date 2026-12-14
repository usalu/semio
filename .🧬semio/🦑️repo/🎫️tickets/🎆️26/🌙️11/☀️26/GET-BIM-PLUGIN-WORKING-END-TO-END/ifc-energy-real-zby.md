# Source-bound IFC4 real properties with numeric bounds

The successor `🗑️generated/zby-energy-real` uses the exact writer and carrier from `zbx-energy-property`, snapshot from `zbw-door-set`, and warm IFC4 module from `zbr-real-property`; its normalized `updates.json` lists file hashes.

The source projection reads the authored unit and both numeric bounds by internally selected template index, accepting finite values whose nanounit scaling remains finite and rejecting other unsupported property metadata. The warm writer and issued path share a bounded stack formatter for the existing `(value * 1e9).round() / 1e9` operation and Rust display; warm formatting falls back to its original expression if the bound is exceeded. The issued donor prepays and retains each fixed-size formatted bound, then incrementally constructs the description and retires under the same source loan.

The existing #19 and new #26 use the same funded indexed real-property step. The new retained cursor gets its predecessor from the actual completed Boolean cursor and keeps its assigned ID private. This does not publish the later property set.

The [language-neutral fixture](ifc-real-bounds.fixture.json) was extracted from the House snapshot and records both distinct units and bounds; an independent JavaScript implementation calculated the GUIDs. Staged Rust tests compare both rows to the warm writer, check rounding and signed zero against the previous warm expression, reject nonfinite bounds, and exercise early/denied admission and retirement. No Cargo build or Rust test was run, so compilation and runtime behavior remain unverified.
