# Compact XML nodes: design (2026-12-23 13:48, by reading `features-large`; no code, sizes not measured with `size_of`)

Measured by a53907d145266fcee (native): about 1,030 bytes and 24 allocations per cell at open (`memory-1223.md`).

## 1. Where the bytes of `<c r="A1"><v>12</v></c>` go

`XmlNode` is an enum whose largest variant is `Element { name: String, attrs: Vec<XmlAttr>, children: XmlChildren }`; `XmlChildren` is `Option<Arc<Page>>`; `Page { length, height, slots: OnceLock<Box<Slot>>, body: Vec<XmlNode> | Vec<XmlChildren> }`; `XmlAttr` is two `String`s.

Estimated sizes: `XmlNode` 56 native / 32 wasm32; `XmlAttr` 48 / 24; `Page` with its `Arc` counts 80 / 56; small heap blocks count 16.

| piece | allocations | native | wasm32 |
|---|---|---|---|
| `c` node in the row's leaf | shared | 56 | 32 |
| name `"c"` | 1 | 16 | 16 |
| attribute vector, **capacity 4** after one `push` | 1 | 192 | 96 |
| `"r"`, `"A1"` | 2 | 32 | 32 |
| `c` child page | 1 | 80 | 56 |
| `c` child leaf, **capacity 4** for one node | 1 | 224 | 128 |
| name `"v"` | 1 | 16 | 16 |
| `v` child page | 1 | 80 | 56 |
| `v` child leaf, **capacity 4** | 1 | 224 | 128 |
| text `"12"` | 1 | 16 | 16 |
| **total** | 10 | **936** | **576** (about 650 with block headers) |

- Each of `s=` and `t=` adds two blocks (32 B) inside the same attribute vector.
- Slack is the largest item: 480 of 936 bytes are unused capacity (`parse_attrs` and the cursor push into empty vectors; `From<Vec<XmlNode>>` keeps the buffer).
- Not in the table, to be measured: page summaries. A fold (size for admission, shared formulas) can publish a slot of about 112 bytes plus its value on every page, and there are two pages per cell. This would explain 24 allocations against 10.
- Line and source identities: the XLSX sources hold the part bytes (about 30 B per cell) and share the tree by `Arc`. In the live tree (`Vec` children) that copy is a second full tree.

## 2. Target: at most 300 bytes and 4 allocations per cell (native)

1. **Exact capacities.** Attributes and children are built in a reused scratch stack and drained into exact buffers.
2. **Single child inline.** `XmlChildren` becomes `Empty | One(Arc<XmlNode>) | Page(Arc<Page>)`. `get`, `iter`, `len`, `first` and `get_mut` keep their signatures; a list turns into a page on the second child. One block of 72 B replaces page plus leaf (304 B).
3. **Names without a block each.** `name` (element and attribute) becomes `XmlName`: a `&'static str` from a fixed vocabulary (`c`, `v`, `r`, `s`, `t`, `row`, ...) or an `Arc<str>` interned per document. It derefs to `str` and compares with `&str`.
4. **Short attribute values inline.** `value` becomes a 24-byte small string (up to 22 bytes without a block); the same type for the single text child.
5. **Summaries only on pages that pay.** A list of `One` is never memoised; its fold is recomputed, which costs one node.

Result per cell, native: node 56, one `r` attribute about 56, two `One` blocks 144, no name, value or text blocks: **about 260 B in 3 allocations**. wasm32: about 160 B.

## 3. Blast radius

- **Users:** 236 files and 1,243 construction or match sites name `XmlNode::Element` or `XmlAttr {` (XLSX 127 files, XML 56, PPTX 18, DOCX 18, BIM 5, SVG 5, layout 2, ZIP 2, others 3). Steps 1, 2 and 5 touch only the XML crate. Steps 3 and 4 change field types: every `name: "c".to_string()` becomes `.into()`; most comparisons compile unchanged through `Deref` and `PartialEq<str>`. They are a repo-wide sweep of their own.
- **Stored forms and digests:** `ToValue`, canonical JSON, Pack, the native XLSX writer and `xml_node_digest` read content, not layout, so the bytes must stay identical. Law: golden bytes and digests of the existing fixtures before and after.
- **Stepped cursors:** `XmlDocumentCursor`, the paged native decoder and the save cursor use the public list API. Their per-step byte quotes change.
- **Retirement and receipts:** `page_birth_bytes`, `node_heap_bytes`, `node_capacity_bytes`, funded edits (`XmlCost`) and `XmlChildrenRetirement` all need the `One` case. This is the delicate part: a wrong quote refuses an edit or release at run time. Laws that count receipts must cover `One` to `Page` and back.

## 4. Smallest first step

Step 1 alone, in the XML crate: exact capacities in `parse_attrs`, the document cursor and the native document decoder. No type or API changes. It removes 480 of 936 bytes (to about 460 native, about 380 wasm32). Law: parse 10,000 cells under the counting allocator, assert every attribute and leaf buffer has `capacity == len` and bytes per cell are at most 550.

Not identical for edits: a later `push` on an exact list reallocates once, which the funded edit already quotes through `copy(room, ...)`.

## 5. Expected limit in the 512 MiB component

Rough, from the browser observation (380 MB at 100,000 cells during import): peak is about 2.8 times one tree. With the refusal ceiling at 85 % (435 MiB) and an assumed 100 MiB for the program itself:

| bytes per cell (native) | cells |
|---|---|
| 1,030 (today) | about 120,000 |
| 460 (step 1) | about 260,000 |
| 300 (target) | about 400,000 |

wasm32 should do better than these. The factor 2.8 and the 100 MiB baseline are not measured; the memory law's table replaces both.
