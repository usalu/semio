# Artifact Tree Library Target Name

The artifact tree view Cargo package retains its package ID and now declares the shorter library target `semio_stdio_contract_editing_artifact_tree_view`. Its sole Cargo consumer explicitly names the original package on the existing dependency key, preserving the consumer's Rust extern alias. A repository-wide Rust search found the alias only in the contract facade's two re-export lines. No lockfile or Rust source was changed; the Cargo alias behavior was established by the shared pinned Cargo oracle. No build was run for this edit.
