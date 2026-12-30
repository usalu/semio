# PDF 1.7 editor robustness audit (2026-12-23)

Method: static reading only. Nothing was built or run. Each finding was traced from the open, save, export or repaint caller to the site. "Confirmed by reading" means the code path was followed to the site and no guard was found on it. "Suspected" means the consequence depends on a path not traced to the end.

Base: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/` (abbreviated `B/` below).

Scope covered: panics in the lexer, xref, filters, JBIG2, CCITT, fonts, content program, encryption and images; allocations sized by file values; object-stream and xref budgets; export graft; lift of actions, destinations and CID widths; pointer and hit-test path; user-visible labels in the view controls.

## Prior findings checked and found fixed in code

Not repeated below.
- Reference cycles in the action, colour space and function lifts (`PRODUCTION-RELIABILITY` 1): `NestingPath` now guards `lift_action_in`, `lift_function_in`, `lift_colour_space_in` (`B/🔨️modules/🎨️colour/🦀️.rs:85-105`, `B/🔨️modules/⬇️lift/🧭️navigation-and-annotations/🦀️.rs:159-170`).
- Save changes the passwords of an encrypted file (reliability 2): opened files keep their original security through `original_security`, and their passwords are refused rather than invented (`B/🔨️modules/🔐️encryption/🗝️custody/🦀️.rs:75-90`).
- Save breaks signatures (reliability 3): a rewrite is announced and signed files are refused (`SAVE-RELIABILITY-2026-12-23.md`, `B/✏️editor/📄️document/🦀️.rs`).
- Non-ASCII passwords rejected (reliability 6): `password_candidates` tries the standard encoding and then raw UTF-8 (`B/🔨️modules/🔐️encryption/🦀️.rs:436-444`).
- Inline ASCII85 `panic!` in `B/🔨️modules/🔤️lexer/🖼️inline-image-span/🦀️.rs:148` is inside `#[cfg(test)]`, so it is not product code.

## Checked, not reached from file content

- `B/🔨️modules/🖋️content/🧵️program/🦀️.rs:482` `expect("selected PDF font codec")`: `start_text` enters `CodecText` only when `fonts.codec(fonts).is_some()` (`:418-421`).
- `B/🔨️modules/🔤️fonts/🗺️cmap/🦀️.rs:452,454` `expect("non-empty")`: guarded by `!base_chars.is_empty()` at `:450`.
- `B/🔨️modules/🔗️xref/🧭️revisions/🦀️.rs:72-104`, `B/🔨️modules/🔤️lexer/🧱️containers/🦀️.rs:297-432` `expect`s: state-machine invariants; no file-controlled path found that breaks them.
- `B/🔨️modules/🗜️filters/🧩️jbig2/🔣️huffman/🦀️.rs:265-274`: `BitSource` returns `Err` past end of data, so the height-class loop in `B/🔨️modules/🗜️filters/🧩️jbig2/🦀️.rs:270-285` terminates.
- JBIG2 symbol widths sum to `total` by construction (`B/🔨️modules/🗜️filters/🧩️jbig2/🦀️.rs:276-303`), so the `collective` index is in range.
- Custody persistence failure is ignored by design (`B/🚪️io/📥️import/🗃️original-custody/🦀️.rs:179`, "leaves the custody in memory only").
- View-control labels are bilingual (`B/✏️editor/🖼️page/🧭️view-controls/🦀️.rs:184-234`). The `pick_label(locale, "en", "de")` argument of "Replace all" is the notice-language argument by design (`B/✏️editor/🫧️transient/🧵️work/🦀️.rs:203`, `B/✏️editor/🖼️page/🔭️view/🎬️actions/🦀️.rs:85`), not a raw code.

## Findings, most severe first

### 1. Flate decompression bomb on open through xref streams (confirmed by reading)
- Where: `B/🔨️modules/🔗️xref/💧️stream/🧭️section/🦀️.rs:237` calls `decode_stream(dict, raw)` with no output budget. It reaches `B/🔨️modules/🗜️filters/🦀️.rs:395-400,527-540` and then `B/🔨️modules/🗜️filters/🌀️bounded-flate/🦀️.rs:293-296` (`drain_flate` uses `PdfFlateCursor::with_framing(usize::MAX, …)`). `collect_output` at `:304-312` grows `decoded` with `try_reserve` only.
- Trigger: a file whose xref stream has `/Filter /FlateDecode` and a deflate body of about 1 MB that inflates to about 1 GB (deflate ratio up to about 1000:1). The same path runs for inline images through `B/🔨️modules/🖋️content/🦀️.rs:478`.
- Effect: the open allocates until memory is exhausted. There is no progress and no cancel. The prior audit recorded `usize::MAX` budgets as unassessed; this is the concrete reachable case.

### 2. CCITT output has no byte budget and is pre-sized from `/Rows` (confirmed by reading)
- Where: `B/🔨️modules/🗜️filters/🧾️ccitt/🦀️.rs:207-240`. `paint` at `:181-199` appends `ceil(columns/8)` bytes per decoded row. Rows are capped only at `MAX_ROWS = 1<<20` (`:9`, `:209`). A two-dimensional V0 code with an empty reference sets `a1 = columns` and breaks (`:149-177`), so one bit of input yields one full row.
- Caller that runs on every repaint with no cancel: `B/✏️editor/🖼️page/🔆️image-preview/🦀️.rs:188` (`&mut |_| true`).
- Trigger A: an image dictionary with `/Filter /CCITTFaxDecode /DecodeParms <</K -1 /Columns 1048576>>` and about 125 KB of `1` bits. This yields about 1M rows of 128 KiB, roughly 128 GB.
- Trigger B: `/Columns 4294967295 /Rows 1000000` with no image data. `out.resize(rows * stride)` at `:238-240` requests about 5×10^14 bytes before any input is read.
- Effect: allocation failure aborts the process, or the wasm guest traps out of memory. The editor dies on repaint, not only on open.

### 3. JBIG2 page grow path bypasses the pixel cap (confirmed by reading)
- Where: `B/🔨️modules/🗜️filters/🧩️jbig2/🦀️.rs:643-644`. `target.pixels.resize(target.width * (region.y + region.height), 0)` has no `MAX_PIXELS` check. The cap is applied only in `Bitmap::new` (`:12`, `:24`).
- Feeders: page info with height `0xFFFFFFFF` is turned into height 0 (`:634`), so the page starts empty and grows. `region.y` is read as an unsigned 32-bit value (`:201-203`).
- Trigger: page info `width 1000, height 0xFFFFFFFF`, then one generic region of 1×1 at `y = 0xFFFFFFF0`. The resize requests about 4×10^12 bytes.
- Effect: allocation abort on a single small segment. Halftone and text regions with a large `y` take the same path through `B/🔨️modules/🗜️filters/🧩️jbig2/🦀️.rs:650-651`.

### 4. JBIG2 halftone grid and per-region bitmaps have no total memory budget (confirmed by reading)
- Where: `B/🔨️modules/🗜️filters/🧩️jbig2/🦀️.rs:427`. `gray = vec![0u32; grid_w * grid_h]` is sized from the header. The grid passes `Bitmap::new` (`:416`), which caps it at 2^28 pixels, so `gray` alone can reach 1 GiB, and `skip` (`:417`) adds 256 MiB.
- Each region bitmap is also up to 2^28 bytes (`:24`), and `decode` (`:612-660`) keeps all of them without a memory budget across segments.
- Trigger: a halftone segment with a 16384×16384 grid, or a few regions of 2^28 pixels each.
- Effect: one stream can require more than the 512 MiB wasm guest. This is a memory bomb on open and on repaint (the image preview calls the same decoder, `B/✏️editor/🖼️page/🔆️image-preview/🦀️.rs:190-192`).

### 5. CID `/W` and `/W2` runs are expanded without a total cap (confirmed by reading)
- Where: `B/🔨️modules/⬇️lift/🪟️resources-and-fonts/🦀️.rs:549` (`/W` ranges, `vec![width; count]`, 65,536 entries, 8 bytes each) and `:576` (`/W2`, 65,536 × `[f64; 3]`, 24 bytes each). The schema projection repeats the lift at `B/🧬️schema/🔎️graph-projection/🪟️resources-and-fonts/🦀️.rs:392-418`.
- The cap is per run (`:546`, `:573`). The number of runs is not capped, and `lift_cid_widths` has no grant or budget.
- Trigger: a CIDFont `/W [0 65535 500 0 65535 500 …]` of about 100 KB, which is roughly 8,000 three-token runs, or `/W2` with five-token groups of about 5,000 runs.
- Effect: about 4 GB for `/W` and about 7 GB for `/W2` on open, from a 100 KB input. No progress and no cancel.

### 6. A link or annotation action is silently dropped when its page reference does not resolve (confirmed by reading lift; save effect suspected)
- Where: `B/🔨️modules/⬇️lift/🧭️navigation-and-annotations/🦀️.rs:13-22` and `:25-47` (`lift_destination` returns `None` when `page_index` fails at `:45`). `page_index` is `B/🔨️modules/⬇️lift/🧩️lifter-and-document/🦀️.rs:207-210`. In `lift_action_node`, the `GoTo` arm uses `lift_destination(&d))?` (`:159-216`), so the whole action becomes `None`. Link annotations take it at `:353`.
- Trigger: `/A << /S /GoTo /D [12 0 R /Fit] >>` where `12 0 R` is not in the page list. For example, a page node that was not admitted, or a reference to a non-page object.
- Effect: the action is removed from the snapshot with no notice and no record. A snapshot-based rewrite then writes the link with no target. The effect on Save depends on whether the annotation is re-lowered from the snapshot. That was not traced to the end.

### 7. Export silently empties resource dictionaries that fail to resolve (confirmed by reading; effect suspected)
- Where: `B/🚪️io/📤️export/🪡️graft/🦀️.rs:416` (`effective_resources` ends in `unwrap_or_default()`) and `:381` (`bind_resources` resolves each section with `unwrap_or_default()`).
- Trigger: a page whose `/Resources` reference does not resolve, or a section that points to a missing object.
- Effect: the page is regenerated with empty or partial resources and export reports success. Fonts and images that the content still names are lost silently.

### 8. Pointer press rebuilds the whole page's object placement (confirmed by reading; per press, not per move)
- Where: `B/✏️editor/🖼️page/🗺️scene/🦀️.rs:430-440` (`hit_test_layers`) calls `page_objects` for the whole page, `Layers::new` and `hidden_operators`, and `FontMeasurements::new` on every call. Callers are `B/✏️editor/🖼️page/🖐️manipulation/🦀️.rs:191` (press), `:535` (pointer step) and `:574` (double click).
- Effect: each press and double click costs O(objects on the page) before any visible feedback. The move path (`canvasPointerMove`, `:551-563`) does not hit-test. This is category 3 on the press path only.

### 9. CCITT `/Rows` and `/K` are truncated silently (confirmed by reading)
- Where: `B/🔨️modules/🗜️filters/🦀️.rs:432` (`rows: int("Rows", 0).max(0) as u32`, `k: int("K", 0) as i32`).
- Trigger: `/Rows 4294967297`. The value wraps to 1 and decodes one row, with no error.
- Effect: silent wrong image dimensions. No notice is raised, and the image is written with a different row count.

### 10. JBIG2 Huffman code length is a `u8` with unchecked `+= 1` (suspected; panics only in builds with overflow checks)
- Where: `B/🔨️modules/🗜️filters/🧩️jbig2/🔣️huffman/🦀️.rs:331-334`.
- Trigger: a custody table whose codes never match and a bit run longer than 255 bits.
- Effect: debug or test builds panic with an overflow. Release builds wrap and continue. The release profile was not checked, so the consequence is suspected.

## Not assessed

- Font, JPX and CFF decoder internals beyond the allocation sites above.
- Whether the annotation save path re-lowers from the snapshot or from retained bytes (needed to finish finding 6).
- The release profile's `overflow-checks` setting (needed to finish finding 10).
- Pointer and hover paths in the TypeScript canvas host, which are outside this subset.
