# Note history pair identity

The configured SDK run created and exported the Note before history failed with `decoded history differs from its selected folder pair`. The physical test journal in `🗑️generated/sdk-tzM7RO/.semio/events.semio` visibly contains outer document alias `sdk-note`, schema `note.document`, and an embedded SPR document UUID with the same schema. This byte inspection is a clue; it is not itself an authentic SPR decode.

Creation in `🌉️mcp/🏠️workspace/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs:61–87` obtains the actual pair from the selected guest, validates its canonical owner and schema, and persists the pair under the caller's artifact ID. Consequently the caller's folder alias need not equal the guest's embedded document identity. `🪪️headless-workspace-state/🦀️.rs:155–165` selects that alias and the bound schema for history.

The storage owner `🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📖️archive-source.rs:145–174` selects the exact latest journal pair, checks its schema and captures a hash seal; `📖️folder-pair/🦀️.rs` receives and hashes its exact SPR under the issued Source. `📖️folder-pair/📜️history/🦀️.rs:172` incorrectly requires the guest's embedded document ID to equal the folder alias, while the schema equality is required. Publication still needs the existing later current-pair seal recheck, and intrinsic decoder identity validation must remain.

A regression should exercise a real encoded pair with distinct folder alias and valid embedded document ID, confirm applied IDs, independently reject schema mismatch and pair changes during the read, and preserve cancellation and paid Source retirement. Production edits are owned separately by domain_flow.
