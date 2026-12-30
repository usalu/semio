# Missing Cargo workspace members in limits

Both limits lock implementations previously expanded only physically present manifests, silently dropping missing literal `[workspace].members` before checking. The TypeScript and native scanners now report `member-missing`, identifying the declaring Cargo.toml, original member and expected manifest. The consistency policy treats this typed code as a hard refusal, with English and German messages. Existing wildcard expansion and exclusion behavior is untouched. Native Windows normalizes separators before resolving dot segments, like the TypeScript implementation.

Shared cases cover missing literals, detection from another surviving member, duplicate spellings, explicitly excluded literals, unmatched wildcard, an excluded wildcard match and Windows separator normalization. The TypeScript regression was red in `20261229T170918473Z-90514-b3fjzl`; final run `20261229T171409649Z-14175-xf9f7q` passed 5 tests and 142 assertions, including independent registered Cargo metadata checks. Cargo rejects an explicitly listed missing member even if excluded. It also rejects the unmatched glob tested separately in `20261229T170759786Z-72670-uwdbje`; the checker intentionally retains its previous glob behavior under this task scope.

A native test in the limits command crate consumes the same fixture (filter `cargo_locks::tests::literal_member_vectors_match_native_lock_findings`). Both changed Rust files passed a tree-sitter syntax check `20261229T171432955Z-14946-kofq8g`; native compilation and Windows execution have not been run while the active release uses compiler capacity. The installed native binary is not yet rebuilt.

The parent queued this exact native test once under session 37915, PID 13786; its result was pending at handoff.
