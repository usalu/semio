# Repo CLI package recovery

The four owned Repo CLI package roots matched sealed cut `49057d1cb8cd` before recovery. `g1-m04` supplied the newer standalone crate manifests and roots through mesh read; every decoded file matched the peer’s declared SHA-256 and length before writing and matched again afterward. Manifests were created exclusively when absent; each source was reread and compared to the old cut immediately before replacement. The peer change replaces inherited `super`/`crate::repo_cli` imports with explicit crate authorities. Serve’s argument module also required its peer-authored standalone reference; all other sampled Serve and Fleet children already matched the peer.

| File | Peer SHA-256 |
| --- | --- |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🦀️.rs | `d88a1d9f0c88082cb628c4f47c62b87ee8286256d21ab03e2b14a5f85e63074f` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/📦️packages/🦀️rust/Cargo.toml | `e31b772c692ba05378f5e64da90574e165cf1b35b8231a4d81213a076f49c4ad` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/🦀️.rs | `f277ef95bc5f0a8ab59c6f73e6b1855f53b716957429e21e91c11de5ed438674` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/⌨️command/📦️packages/🦀️rust/Cargo.toml | `ee87a5d663cde28e6f3a631c150478d7cae33a9fadd73b87607e5f4757418b02` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔒️leases/⌨️command/🦀️.rs | `25a677276c87a241042574d4a11986e6bb8c550c7c723416ed3dbf63697cccca` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔒️leases/⌨️command/📦️packages/🦀️rust/Cargo.toml | `74cc8d68c608348c3187a1e7a39b2d1273144fc7fc1a006edb3e541db03262fb` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🪪️session/🦀️.rs | `324ac49a2ce3061c041f7e8883ede03b1f3a0fcf29c1b5f4ea7733759fb33f02` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🪪️session/📦️packages/🦀️rust/Cargo.toml | `917c6404915c6967efeedbe634b3a5ffb99ebe121b9bdbf7a0f34a300ca9bd9a` |
| 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/⌨️command/🚦️arguments/🦀️.rs | `e095dd5181bb726105ecae7dfa72b5003730991bed5167c8d2f80bebb58bb050` |

Peer read receipts: `20261220T101305997Z-23400-i3c9k3` (listing), `20261220T101337632Z-23868-5pzykx` (content comparison), and guarded write `20261220T101534777Z-25005-uwe178`. Rust parser-only checks passed for all five changed sources; path dependencies had manifests at the last sample. No Cargo compilation was started. Live launcher-context lacked `native_build_operation_index`, required by Serve arguments; that separate dependency was reported to the parent for coordinated recovery.
