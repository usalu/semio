# Store ByteReference crate-name repair

The 15604 adb9 snapshot failed E0433 at `🏪️store/🚪️io/🦀️.rs:73`. Its sealed manifest and Cargo.lock already declared `semio-framework-replication`; the manifest's snapshot row SHA-256 `38781f69bf64f2302eed9b785b7d4a0bc7c13a6f6255ea642b531a30c1b286b2` matched both frozen and live bytes. The exact underlying cause was the dependency's `[lib] name = "protocol"`; its facade explicitly reexports `ByteReference`, so Rust resolves the type as `protocol::ByteReference`.

The text I/O trait, SpaceMember trait and its ArtifactStore implementation each used the nonexistent `semio_framework_replication::ByteReference`. The latter two have the same direct workspace dependency. Under exact claims, all three paths were changed to `protocol::ByteReference`. No dependency or lock change was needed. A Store-tree scan found only two other matches, both prose comments.

The [neutral Cargo identity fixture](store-byte-reference-crate.json) and [actual linkage test](store-byte-reference-crate.test.ts) independently parse each relevant manifest with Bun TOML and smol-toml, inspect the real facade export, and check all three live signatures. The test was red on live pre-fix source (run 20261228T131931059Z-45322-vwa3nq) and green afterward: 1 test / 17 assertions (20261228T131942031Z-45658-iv84om). All three edited Rust files parse with Tree-sitter (20261228T131956234Z-46073-t119e3). No native compiler was run; these checks do not replace the required managed compile.

Post-change SHA-256: text I/O `2538689eee7d3bf01f74da5f121110f630a06548045bdb0913a44eb2f77340c0`; member trait `a5df097df75dcd5f97ae37e2dc76f8e7ba39efad84856862c2fd298eb0436b7d`; member implementation `c9eb5f888c31f6480953413ac7309413e0fb2e361b6064d18c614a022336c98d`.
