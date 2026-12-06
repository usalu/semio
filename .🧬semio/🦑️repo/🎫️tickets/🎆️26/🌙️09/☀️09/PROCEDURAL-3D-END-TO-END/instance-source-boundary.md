# Instance App Source Boundary

The WGPU source admission refusal matched the live, cfg-selected instance-app crate: the real source reader counted 16 files and 263,547 bytes against the authored 262,144-byte limit. The reported `root-read.rs` 14,240-byte allowance was the remaining total budget, not an earlier observation of that file. No limit or custody was weakened.

The two existing source files now use local imports for already-referenced types and functions, reducing the same admitted closure to 261,516 bytes (628 bytes of headroom), 16 files and 3,165 active lines. The ticket-local `instance-source-boundary.test.ts` failed against the pre-change source then passed using the actual Rust closure reader, Bun TOML and a SQLite aggregate. It also parses both edited files using the registered Rust compiler. Two tests and six assertions passed. The compiler parse does not resolve or typecheck the full dependency graph; the WGPU build remains the authoritative typecheck. The small remaining byte margin is vulnerable to concurrent source additions.

The final light verification used the already-registered Bun executable because the repository entry point was concurrently failing on a missing `snapshotEditHealthScopeV1` export. No compiler build, live launch or active process was started or modified.
