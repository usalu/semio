# Cargo workspace duplicate

The root Cargo.toml listed the deflate Rust crate twice, at member indexes 0 and 323. The first entry was removed, preserving the existing canonical entry. A scan of 7,154 Cargo.toml files using Bun TOML found no other duplicate members or exclude entries. The Cargo workspace contribution parser already rejects duplicate entries and its language-neutral fixtures cover that guard. No release build was started.
