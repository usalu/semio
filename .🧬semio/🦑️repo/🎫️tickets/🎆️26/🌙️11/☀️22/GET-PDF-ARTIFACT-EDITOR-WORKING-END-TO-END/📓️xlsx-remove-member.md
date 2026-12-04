# XLSX retained-remove member authority

The `434dd76f83a6` snapshot listed the new retained-remove package in XLSX Cargo's generated `workspace.members`, but its authored repository member-manifest rule only matched `📦️packages/🦀️rust/Cargo.toml`. The real `📦️packages/🦀️remove/Cargo.toml` therefore had no authored inventory authority. The XLSX workspace now includes that one exact manifest path in `workspace.metadata.semio.repository.member-manifests`; the generated Cargo membership and lock were unchanged.

The actual repo workspace inventory API reproduced that the frozen source does not admit the target and that the live source selects the XLSX workspace and returns the exact retained-remove package. Bun's TOML reader confirms this is the only nonstandard leaf in the existing XLSX member list. No Cargo or compiler was run; fresh actual Stdio preparation and compilation remain required.
