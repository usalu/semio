# One edit and one tool key on a 50,000 element BIM model (2026-12-23)

Read from the live source; nothing compiled, run or changed. Line numbers are of the live tree at the time of reading (others edit it).
S = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `S/✏️editor`, G = `S/🧬️schema/💡️inferences/🕸️model-graph`, F = `🧰️framework`.

**No large-model number is measured.** `E/🧪️tests/⏱️edit-cost` has not been run (no table in the ticket). The only measured numbers are for the house (`performance-1223-2.md`: tool key 219 ms, "Add Material" 528 to 579 ms, both above target before any size effect). Every ms below is an **estimate (est.)**, wasm guest, model of `edit_cost` (100 storeys, about 48,000 walls, 2,200 openings).

## Verdict

An edit is far above 200 ms at 50,000 elements (est. 0.4 to 1 s before first picture). Shared pages remove the copy, compare and diff costs (about half, est.). The other half is the plan walk and per-render whole-model scans, which need their own work.

## Costs of one edit

n = rows. "own" = own command, "other" = undo, peer edit, load.

| # | Cost | Where | When | Growth | est. ms | Matters |
|---|---|---|---|---|---:|---|
| 1 | Post root: clone of the **whole** snapshot, one unstepped turn | BIM picks the cold factory `E/🖥️play-app:446`; `F/…/🏪️store/📬️paged-one-item/❄️cold-apply:238`; `F/…/📡️replication/🎮️mutation/🔺️diff:120` | own | n | 20–60 | yes, blocks |
| 2 | **Each touched collection is rebuilt**: every record cloned again and `cold_insert`ed (binary search each) | `S/🧬️schema/🔺️diff/🧮️algebra:233-248` | own, twice with 3 | n log n | 30–80 | yes (**not listed before**) |
| 3 | Same rebuild on the session's `previous` | `G/📡️session:425`; multi-mutation commands also clone the snapshot, `G/🧳️instance:195` | own | n log n | 30–80 | yes |
| 4 | Deep `previous == snapshot` | `G/📡️session:474` | own (equal, walks all); other (stops early) | n | 5–20 | yes |
| 5 | `touched_between`: two lookups per row | `S/🧬️schema/🔺️diff:164` (called `session:479`) | other | n log n | 15–40 | yes for undo |
| 6 | Previous-snapshot clone | `session:616` | other (own edits are `held`) | n | 20–60 | yes for undo |
| 7 | Retiring the displaced snapshot in stepped turns | derived `RetireOwned` of `ModelSnapshot` | every commit, after the picture | n × fields | unknown | throughput, memory |
| 8 | **Plan build**: every node of every kind, about 200,000 (node count est. in `edit-hash-1223.md`) | `G/🧭️plan:50`; called by each new update `F/…/💡️inference/🏁️driver:216`, again by `demand` `🔄️field-update:169`, again for `live` in each partial run `session:611` | every run and background slice | n per call, 2–3 calls a slice | 50–150 per call | **largest** |
| 9 | Walk of the planned nodes (carry or hash), though one wall computes few | `step_field_cold`, driver:336 | every edit | n | 50–200 | yes |
| 10 | Whole-model nodes recompute: diagnostic index, structural analysis, project totals, option scope (only with options), clash sets (pairwise), sections and elevations (hidden lines) | table in `commit-compute-1222.md` | background, or when shown | n, clashes and hidden lines worse | unknown | completion, not first picture |
| 11 | `count_on`: all ids of all kinds allocated, each id searched through the kind table (`storey_of`) | `E/🎛️chrome:35-37` | every status render | n × kinds × log n | 30–100 | yes. `edit-latency` says `storey_of_row` is used; **live still calls `storey_of`** |
| 12 | Hidden count: set of all element id strings, 3 lookups each | `S/🖌️render:157-163`, `option-rules:13-15`, from `chrome::facts` `E/🎛️chrome:56-77` | only with hide/isolate | n log n | 20–60 | when hiding. `facts` is otherwise cheap |
| 13 | Interaction topology, both domains, three strings per node | `E/🖥️play-app:502`, `E/🕹️interaction:75-127`; `F/…/🔌️plugin/…/🧭️interaction:250` skips it with nothing selected | every edit with a selection (normal after create) | n log n | 20–60 | yes |
| 14 | Outliner: grouping all elements once per render | `E/📌️panels/🌳️outliner:271` | edits with scope `Full`, panel open | n | 10–40 | yes |
| 15 | World scene lanes re-encoded for all storeys | `E/🖥️play-app:199-200` | world shown: every revision | n shown | 50–300 | yes |
| 16 | Schedule table from the live snapshot reads every candidate element | `S/🧬️schema/💡️inferences/📋️schedules/⏱️live` | schedule shown, checks open | n | unknown | when shown |

Plan demand: the computes are bounded by the storey (500), the plan build and walk (8, 9) are not.

## Costs of one tool key

No snapshot clone, no compare (settled stamp, `session` `begin_sync_at`). Still linear:
- status line, 11 and 12 (est. 30–100 ms);
- world shown: arming a drawing tool changes `SceneKey` (`armed`), 15 (est. 50–300 ms). Fix already proposed: `PreparedScenePages::with_lane`;
- section shown: linear only when its key changes;
- pointer moves, not keys: the area and annotate tools clone the snapshot per probe (`E/🧵️gestures/🧩️area:112,140`, `📏️annotate:204`): est. 20–60 ms each today, fixed by shared pages.

Plan layer (`compose` over cached items) is storey-bounded. Not audited: mutation `diff`/`inverse` scans, store sealing and hashing, history save and open (see `large-documents-1223.md`; open limits probably bite before 50,000 elements).

## Shared pages for `RetainedOrderedMap`

Extends `retained-map-shared-pages-1223.md`. All under `F/🔨️modules/🌱️value/🧬️retained-clone/🗺️ordered-map/`.

### Layout

- `map = { root: Option<SharedOwner<Directory>> }`
- `Directory = { pages: Vec<SharedOwner<Page>>, ends: Vec<u32> (cumulative), len }`
- `Page = Vec<SharedOwner<(K, V)>>`, capacity 16, occupancy variable (merge neighbours when both fit in one).

Entries are shared one by one, so copying a page is 16 alias increments: the edit cursors need no `K`/`V` clone, and a difference is known per row by pointer. Price: one allocation per row. `SharedOwner` is the one of `🗂️ordered/🔗️immutable-alias`.

Not chosen: switching to `OrderedMap` (`🗂️ordered`, already persistent). It has `String` keys only (the map is also used with `u64`/`u128`), iterates by rank (`O(log n)` a step), compares deep, and has no in-place cold API, which BIM code relies on. Take its election and retirement pattern, not its tree.

### API

| API | Behaviour |
|---|---|
| `len`, `get`, `get_index`, `iter`, `keys`, `values` | unchanged signatures; ordinal access binary-searches `ends` |
| `clone` | O(1) |
| `ptr_eq(&other)` | same root |
| `differences(&after)` (new) | ordered `Added`/`Removed`/`Changed` keys; skips shared pages and entries |
| `==` | same root → true; else length, then first difference (value compare only for unshared entries) |
| `cold_insert`, `cold_remove`, `get_mut` | copy directory, page, and for `get_mut` the entry; `V: Clone` |
| `iter_mut`, `values_mut`, `cold_retain`, `into_entries` | unshare everything they hand out; need `Clone`; audit callers |
| `.pages` field | private; users move to an accessor |

`==` with pointer shortcut calls a shared `NaN` value equal to itself. Accept and state it in a law.

Iteration order and serialized bytes stay as today.

### Cursors, accounting, laws

- **Clone**: becomes the existing alias cursor (`RetainedAliasCursor`, as `OrderedMap` does): one item, a pointer of copy bytes, no capacity. The nine-field seed tables go.
- **Insert/remove**: lookup unchanged; then copy directory (one alias a step), copy the page (one alias a step), splice, split or merge, rewrite later `ends` (chunked), publish. The cross-page shift and directory-growth phases go. The input map is never mutated, so cancel only retires the unpublished copies.
- **Retirement**: own cursor. For root, then each page, then each entry: first **elect** (drop the alias, zero release bytes, learn whether it was last), only then quote release bytes and descend. This keeps the quote stable although "who is last" is decided late (pattern: `elected_node` in `🗂️ordered`, `Retirement`, line 306). Not last → the subtree is skipped, so retiring a displaced snapshot costs only what the edit unshared.
- **Accounting**: capacity is charged once, to the producer that allocates; release bytes are credited to the electing last owner. Any budget that sums bytes per snapshot must count unique allocations.
- **Laws that change**: "clone copies every byte" and its fixtures; per-owner "born = released" becomes "born by all owners = released by all owners, in any retirement order".

### Compare and `touched_between`

Untouched collection: one pointer compare. Edited collection: O(pages + 16 × changed pages). `touched_between` (`S/🧬️schema/🔺️diff:164`) becomes `differences` per collection, which also gives the plan cache and the indexes below their change list. Sharing exists only along one lineage: a decoded or loaded snapshot shares nothing and compares as today.

**Required with it:** `KeyedDelta::write_into` must be `base.clone()` plus `cold_insert`/`cold_remove` per entry. Without that every touched collection is rebuilt and all identity is lost. This one change also helps today: dropping the full rebuild to k in-place inserts on a clone.

### Out-of-order insert

Today it shifts one entry through every later page (about 2,500 pages at 40,000 rows) and would unshare them all. New: search O(log n), one page copied, at most one split, directory of about 3,000–4,000 aliases and `ends` rewritten: est. well under 1 ms. Append (ascending ids) starts a new page instead of splitting, so sorted builds stay full. If the flat directory shows up in a profile, a second level is a later change behind the same API.

### Migration order

1. `write_into` in place (BIM only, no framework change).
2. Law and differential harness against `BTreeMap`, green on today's map first.
3. Privatise `.pages`; move `🚦️native` and other users to accessors.
4. Layout, cold API, serde/value codecs, `differences`, `==`, together with alias clone and retirement cursor (`Drop` of a shared root must be correct from the first day).
5. Insert, remove, lookup cursors on the new layout.
6. Store laws and fixtures for clone and retirement accounting.
7. BIM: `touched_between` on `differences`; drop the session's recorded-diff apply to `previous` in favour of holding the committed snapshot (O(1) clone).

4 to 6 land as one batch: the types do not allow a half state, and there is no compatibility layer.

### Risks

- Retirement protocol: a double or missed election leaks or double-counts. Highest risk, about 1,350 lines of funded cursors.
- Memory: about one extra allocation per row in a 512 MiB guest. Measure before and after.
- Decode birth cost rises (one publication per row): first open, already slow, must not regress.
- History that keeps many snapshots now keeps shared pages alive: less memory, but release happens later than some budgets expect.
- New `Send + Sync + 'static` bounds on `K`/`V` reach all users of the module (BIM, norm, puzzle, procedural, note, gis and others).
- Shared pages alone are not visible as 200 ms: items 8 to 15 remain.

### Proof

- Differential: random insert, remove, `get_mut`, retain, clone against `BTreeMap`, including out-of-order keys, splits, merges; language-agnostic vector file, `BTreeMap` as the third-party oracle.
- Isolation: after editing a clone, the original serializes to the same bytes.
- Sharing: one edit of 50,000 rows allocates a number of pages and entries independent of n (counted, not timed); `differences` visits only unshared pages.
- `differences` and `==` equal the naive answers, also for two maps built separately.
- Bytes on the wire identical to today's fixtures.
- Cursors: cancel after every step of insert, remove, clone, retirement; every grant of one item; born = released over all owners in both retirement orders.
- BIM: `touched_between` equals today's output on the diff fixtures; `edit_cost` before and after (add a column for diff apply and for plan build alone, both missing now).

## What the 200 ms budget also needs (separate from the map)

1. Plan: keep it in the session and patch it from the change list; never rebuild it per slice (8, 9). Start here: largest and independent of the map.
2. One maintained index (children by storey and host, counts) updated from the change list, read by status, hidden count, topology, outliner (11–14).
3. World and section lanes per storey (15).

Order by gain (est.): measure with `edit_cost` → `write_into` → plan reuse → status count → shared pages → index → scene lanes.
