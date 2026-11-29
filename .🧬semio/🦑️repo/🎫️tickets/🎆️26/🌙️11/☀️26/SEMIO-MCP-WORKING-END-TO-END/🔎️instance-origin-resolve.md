# resolve_native_instance_origin (2026-11-29)

## Finding
`resolve_native_instance_origin` (`🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧊️compiled-components/🦀️.rs`) is called by `NativeInstanceHome::with_native` for every borrow of the instance, and the post-turn history capture borrows many times per poll. The sample frames of the function are inclusive of the callback (`+ 764` is the call into `run`), which is why 14 % looked like the cost. The function's own work was the `HashMap<[u8;32],_>::get` through std `RandomState` (SipHash 1-3 of the length prefix plus 32 bytes): in the old `hc/sample0.txt` 241 self samples, 237 of them in `get`, 126 in `hash_one`, against 861 for the callback.

The result (the compiled parent of one package hash) does not change during an open, but the lookup also has to see the cache change (publication, custody counts, removal), so no per-open copy is held: the fix makes the lookup itself cheap with identical semantics.

## Change
`compiled-components/🦀️.rs`: `PackageHashMap<T>` = `HashMap<[u8;32], T, BuildHasherDefault<PackageHashFold>>`; `PackageHashFold` folds the leading 8 bytes of the (already uniform) package digest, ignores the length prefix. `compiled_components()` uses it. Same key equality (full 32 bytes), so hits, misses, custody counts and invalidation are unchanged.

## Tests
- Fixture `🧪️tests/🧫️fixtures/origin-lookup.json` (insert/get/remove steps, including keys sharing the folded prefix and zero-padded variants).
- Rust `🧪️tests/origin-lookup.rs`: `folded_package_hash_map_matches_a_standard_map_for_every_fixture_step`; `repeated_origin_resolution_equals_a_fresh_resolve_and_unknown_origins_refuse` (three resolves equal `cached_component`, other hash and other cache generation refuse).
- Bun `🧪️tests/origin-lookup.test.ts` replays the same fixture on a plain Map.
- NOT RUN: `cargo test -p semio-os-mcp-plugin-runtime --lib` does not compile for reasons outside this change (`🪶️sqlite/🧪️tests/guest-input-slot.rs` calls `close_retirement_recipient` and `RetainedWorkPoll::unwrap` that no longer exist). The library and the binary compile with the change.

## Measurement (`🗑️generated/semio-os-mcp-lookup`, `sample` 8 s at ~40 s into the open, `sample-lookup.txt`)
resolve self samples (lookup, try_lock): 50 against 2 767 in its callback (1.8 %), before about 320 against 861 (27 % of the callback). `PackageHashFold` hashing no longer appears in the profile. Probe `artifact_create kind=s.note.note`: still `BUDGET_EXCEEDED`, after 40 completed turns and 15.67 G fuel (previous binary: 27 turns, 10.6 G; other agents' changes are in this build too, so not all of it is this fix).
