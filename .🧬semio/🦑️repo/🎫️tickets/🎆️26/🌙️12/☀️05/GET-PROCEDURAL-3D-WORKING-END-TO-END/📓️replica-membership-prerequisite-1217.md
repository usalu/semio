# Replica Membership Prerequisite

The live Rust source still imports and calls `reconcile_workspace_membership` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/🦀️.rs`, lines 10 and 170. A search of framework Rust files found no definition or other occurrence. The sibling `🔀️merge/🦀️.rs` defines `merge_text`, but no workspace membership function.

The TypeScript `🛬️materialise/🟦️.ts` imports and calls `reconcileWorkspaceMembershipV1`, while `🔀️merge/🟦️.ts` has no reconcile or membership occurrence. A membership fixture exists at `🔀️merge/🧪️tests/🧫️fixtures/🧭️membership/🔣️.json`. No existing Rust function was identified to substitute. The source was inspected without modification or build.
