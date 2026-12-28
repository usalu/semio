# 🗜️ Compact layer rows (stage g)

**Verdict.** 50,000 objects do not fit today. Compact rows are needed for 50,000, not for 10,000 (row sharing is enough there). They are **not enough by themselves**: rows must be shared between snapshots, and the scene must stop holding a copy and painted geometry for every layer. **The file and wire format does not change.** Read on 2026-12-24; nothing compiled with Cargo or run in the guest.

## How the numbers were made

- **size_of of a replica** (standalone `rustc`, `wasm32-unknown-unknown`, nightly-2026-07-20; field types copied by hand): layer node **840 B** (every kind, sized by the largest variant; its `base` alone is 616), path segment 56, `PagedList` header 32, `PagedUtf8` 36, page node 196, proposed row 152, style 464, scene node 640, painted geometry 168.
- **Model** (script over 268 distinct layers from 296 fixture JSON files, plus synthetic layers): each allocation = `max(16, align8(n+4))` (assumed dlmalloc). A non-empty default list = a 196 B page node + a full payload page (`4096 / size_of` slots). A non-empty string = page node + one 12 B chunk slot + bytes (three allocations). This is the decode, `push` and `clone` path; retained clones use pages of at most 2 KiB and are smaller.
- **A real measurement needs** a `wasm32-wasip2` test that installs `HeapWitness` (`⏱️trace/🧮️memory`), decodes the `🐘️large-document` generator extended by this mix, and reads retained bytes and `memory.size` after load, after 64 edits and after the first picture.

## Bytes per layer (document only)

"New" is the format below with shared styles; "own style" is the worst case where no two layers share one.

| Kind | Today, fixture median (max) | Today, synthetic | New | New, own style |
| --- | --- | --- | --- | --- |
| path (fixtures: 2–10 segments) | 5,882 (18,762) | 20 cubic: 5,882 · 200: 14,674 · 1,000: 61,930 | 20: 1,084 · 200: 9,900 | +480 |
| rect, ellipse, circle, line | 1,818 (6,122) | rect 1,818; with gradient 6,106 | 172 | 652 |
| polygon | 6,122 (10,426) | 6 points: 6,122 | 228–276 | 708–756 |
| text | 1,818 (6,122) | 40 chars: 1,850 | 332–364 | 812–844 |
| image layer (pixels not counted) | 1,818 | 1,818 | 260 | 740 |
| trace | 1,818 | – | 260 | 740 |
| group (plus its children's rows) | 1,786 (6,090) | 10 children: 1,786 | 388–420 | 868–900 |
| boolean | 6,554 (282,538) | 2 operands: 6,554 | 228 | 708 |

Today each layer is 840 B inline plus, per fixture median, 11 heap allocations and one 4 KiB list page (path) or 12 allocations and no list page (plain shape, text, image); new is a 4 B handle plus 1–3 allocations.

Check against `🏔️large-drawings.md`: "path about 6.5 KB" is close (5.9 KB), but it is flat from 1 to 73 segments because the page is reserved whole. "Shape about 2.5 KB" is wrong both ways: 1.8 KB for a plain shape, 6.1 KB as soon as it owns any list (polygon, gradient, dash). The notes missed the largest fixed cost, the 840 B enum slot. Its copy sizes (125–325 MB at 50,000) hold.

**Document totals** (MiB, one copy). Mix: 60 % path of 20 cubic segments, 25 % rect, 8 % text of 40 characters, 4 % groups, 2 % images, 1 % booleans; ids and names inline (fixtures: longest 16 bytes, none above 22).

| Layers | Today | Sharing only | Exact pages, same types | **New** (own style) | Allocations today → new |
| --- | --- | --- | --- | --- | --- |
| 10,000 mix | 41 | 41 | 23 | **7** (12) | 114,000 → 19,000 |
| 50,000 mix | 205 | 205 | 117 | **36** (59) | 570,000 → 94,000 |
| 50,000 generator squares | 281 | 281 | – | **12** (35) | 550,000 → 100,000 |

Exact-size pages alone are a cheap step but still leave the 840 B slot and three allocations a string.

## What else counts against the 512 MiB

Refusal at 85 % = **435 MiB**, minus 8 MiB stack and the unmeasured baseline (code data, runtime, fonts).

- **History.** Draw installs the snapshot retirement factory, so genesis, current, tail undo and 8–16 ring snapshots can all be full copies (by reading; not observed). Up to 19 × 41 MiB at 10,000 today. Even with compact rows, 19 × 36 MiB does not fit: **sharing is mandatory**. With shared rows a snapshot costs 4 B per row (0.2 MiB at 50,000) plus changed rows.
- **Scene and paint.** `DocumentSceneNode` copies id, blend mode, style and segments; `PreparedGeometry` adds flattened polygons. Model, 50,000 mix, all layers prepared: **185 MiB at 4 points a curve, 481 MiB at 16** (the point count is an assumption; flattening follows zoom). A 20-curve path alone is 5.6–16 KB. A rebuild holds the previous build too. **This does not fit whatever the rows cost.**
- Not measured: UI layer JSON and chunks, causal ledger, history entries and inverses, decode transients (80 MiB archive and, on the value path, a `DslValue` tree of about a million segment objects at 50,000; **this may be the real peak and must be measured first**), image pixels (4 B each), export raster (up to about 256 MiB until banded).

Proposed budgets at 50,000: document 60 MiB, history rows 64 MiB (not the 256 MiB of `HISTORY_ROW_BYTES`), painted geometry 64 MiB, indexes 8 MiB; about 230 MiB stays for baseline and transients.

## The row

`DrawingSnapshot.layers` and group children become `SharedList<DrawingLayer>` (handles; `Shared<T>` as prepared for step 4). `DrawingLayer` is one allocation:

- `stamp: u64`, new on every birth or change (cache key; never persisted).
- `id`, `name`: `InlineText`, up to 22 bytes inline, else one exact box.
- `transform: [f64; 6]`, `flags: u8` (visible, locked, isolation).
- `style: Shared<LayerStyle>`: opacity, blend code, fill rule, fill, stroke, compositing. Equal styles are shared by an interner owned by the job that builds rows (decode, import, paste, apply) and retired with it; no global table, nothing persisted.
- `body`, by kind:
  - path: `Shared<SegmentPack>`: verbs as bytes and coordinates as `f64` in one exact block, at most 512 segments a block (under the 64 KiB contiguous ceiling), paged above. Own handle, so moving or restyling never copies geometry.
  - rect, ellipse, circle, line: up to four numbers inline. Polygon points, boolean operands, dash, stops: exact boxes, paged only above 4 KiB.
  - text, image, trace: one exact box. Group: `SharedList` with exact-size pages for small groups.
  - Closed vocabularies (blend mode, shape kind, operation) are one byte; a value outside them keeps its text, so bytes round-trip.

**Retirement and accounting.** Unchanged rules: each allocation (row, style, pack, page) is charged by the job that creates it and released once, by its last holder; a shared holder quotes 0 bytes. Totals are counted at birth and subtracted at final release (the `Ledger`), never summed from release quotes. Teardown of a pack is one step per block.

**Persisted bytes: unchanged.** Pack, JSON, DSL, SQLite, mutations, diffs and the clipboard keep today's authored `DrawingLayerNode` shape and field order. The row is an in-memory form; codecs write it as that shape. The recorded-bytes fixtures must pass unmodified.

## What changes, and what b–e build on

- **Types.** `DrawingSnapshot.layers`, `DrawingGroupBody.children` and every reader of `DrawingLayerBase` or a body's fields. `DrawingLayerNode`, the bodies and `PathSegment` stay as the authored and wire values (mutation payloads, import, clipboard). 207 Rust files name these types, 77 of them tests.
- **Framework.** Canonical JSON, DSL record and native receiving lend `&dyn` children today; a packed row has no such field to lend. They need by-value or cursor child views. This is the hard part and needs the framework owners.
- **Interface first.** Before b–e, add `DrawingLayerView<'a>` over today's types; storage swaps under it later:

```text
stamp() kind() id() name() flags() transform() style() -> (&LayerStyle view, style key)
segments(from) -> resumable iterator of PathSegment by value    children() / operands()
shape() text() image() trace()                                  to_node() -> DrawingLayerNode
```

| Stage | Uses | Must not |
| --- | --- | --- |
| b culling and reuse | `(stamp, view scale)` keys chunk and geometry caches; geometry only for visible chunks, under the byte budget | hash content, or copy segments, style or strings into scene nodes (hold the row handle) |
| c picking | grid of `(ordinal, bounds, stamp)`; `segments(from)` for the exact test | keep its own geometry copy for every layer |
| d layer list | `name()`, `kind()`, `flags()` for the window and the match job | materialise a `DrawingLayerNode` per row |
| e export | view and segment cursor straight into the writers, banded raster | collect owned nodes or a full scene plan |

**Order and size.** (1) view trait, small, with b; (2) `Shared` rows (already prepared, blind): enough for 10,000; (3) styles and segment packs, then the compact base, with hand-written codecs. Step 3 is large: a new row module and nine trait implementations per type, the framework child views, about 60 mutating sites in some 16 files, and the 207 readers moved to the view (most mechanically, but by hand). One owner, with a compiler; it cannot be prepared blind.

**Tests.** A language-agnostic fixture states the mix and a byte ceiling per kind; the Rust test asserts it with `HeapWitness` on wasm32; round-trip against the recorded bytes, with `structuredClone` size of the JSON as the third-party reference for the layer content.
