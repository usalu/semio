# RetainedOrderedMap with shared pages: findings (commit-compute, 2026-12-23)

Status: postponed by the coordinator; own ticket if `✏️editor/🧪️tests/⏱️edit-cost` shows it matters. No code was changed.

All paths under `🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🗺️ordered-map/`.

## Layout today (`🗂️map-core/🦀️.rs`)
- `pages: Vec<Vec<(K, V)>>` (public, `doc(hidden)`), `len`. Page capacity 16.
- Dense: every page but the last is full, so entry `i` is `pages[i / 16][i % 16]`. `search` is a binary search over ordinals through `get_index`.
- `cold_insert` and `cold_remove` shift one entry through every later page: an edit near the front touches all pages.
- `Clone`, `PartialEq`, `Eq` are derived: deep, no sharing, nothing to compare by pointer.
- Serialized as a plain ordered map (`serialize_map`); deserialization rebuilds with `cold_insert`. A new layout keeps the bytes as long as iteration order is kept.
- No `Arc` anywhere in the module. Send/Sync follow from `K`, `V`.

## Ownership (what a change has to redo)
- `🔁️clone-cursor`: delegates to the `VecCursor` of `Vec<Vec<(K, V)>>`; its state is native-seeded field by field (size and write tables).
- `✏️edit/➕️insert-cursor` (about 310 dense lines, 15 or more phases): moves entries between pages and grows the directory; every step quotes copy, capacity and release bytes (`next_advance_demands`) before acting.
- `✏️edit/➖️remove`, `✏️edit/🎟️lease`, `✏️edit/📥️workspace`, `✏️edit/♻️retirement`: all own `Vec<Vec<(K, V)>>`.
- `RetireOwned` reuses the retirement cursor of `Vec<Vec<(K, V)>>`.
- About 1,350 lines in the module; `.pages` is also used in the module's `🚦️native`.

## Why shared pages are not a small change
1. "One edit copies one page" needs variable-fill pages, so a new ordinal index (cumulative counts or a tree). That changes `get`, `get_index`, `search`, insert, remove and lookup cursors.
2. With a shared page, the bytes a release returns depend on who drops last. That can change between the quote and the release, which the quote-then-grant cursors reject.
3. A primitive for exactly that exists: `🗂️ordered/🔗️immutable-alias` (`SharedOwner`, release of the final header separately from the payload) and `🔗️issuance-clone` (`SealedShared<T>: RetainedClone`). Pages would be `SealedShared<Page>`; every cursor above has to be rebuilt on it.

## Laws the change needs
- Clone plus one edit in 50,000 rows touches a number of rows independent of the size.
- Differential test against `std::collections::BTreeMap` with random operations.
- Serialized bytes identical to today's.
- A page shared by two owners is charged and released once.

## What still stays linear in BIM without it
`begin_sync_at` compare and `touched_between`, the previous-snapshot clone in `finish_cold`, the selection topology built by the framework, the status count.
