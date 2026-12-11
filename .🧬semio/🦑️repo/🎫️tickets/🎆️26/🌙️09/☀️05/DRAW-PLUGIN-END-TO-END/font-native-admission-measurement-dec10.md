# Native font workspace admission measurement

The live native context owner calls `FontWorkingMapping::admit(limits.max_glyphs)` before copying the original glyphs. Its `contiguous` helper checks item, capacity and depth grants, computes `maximum * size_of::<GlyphSlot>()`, and on sufficient funding performs one `Vec::try_reserve_exact` allocation and records the allocator's actual capacity. That first reservation returns incomplete; a later call observes the capacity and returns complete, after which the owner uses `set_len(maximum)` on `MaybeUninit` slots. It does **not** initialize or write every slot. Those are two admission calls and one allocation work unit when funding is immediately available; they need not be two externally scheduled turns because the producer may have more fuel.

Denied admission leaves the empty Vec unchanged. Each copied or inserted glyph writes one initialized record; moving the gap writes one real record per admitted step. Publication transfers the original allocation pointer and exact capacity to `FontClusterMapping.glyphs` using `Vec::from_raw_parts`, after compacting the initialized prefix. The existing actual Rust unit test checks pointer and capacity identity and zero heap allocation during its gap edits and transfer; that test was read, not rerun here.

## Standalone host probe

`font-native-admission-probe.rs` reproduces the relevant field shapes, `MaybeUninit` reserve/set-length, writes 1, 4 or 16 glyphs, asserts the original pointer and capacity at transfer, and counts allocator requests. It is not linked to the production crate, work ledger, host allocator hooks or WASM. Rust's default struct layout is not a cross-target ABI guarantee. On this ARM64 macOS host with the current pinned nightly and `-O`, the stand-in slot was 32 bytes, alignment 8. Every iteration made one allocator call. Each 65,536-slot reserve requested and obtained 2,097,152 bytes; the illustrative 16-slot allocation requested 512 bytes. Capacity is allocation authority/requested backing, not a measurement of committed physical pages or RSS.

Each row below is one warmed 20,000-iteration process-local sample; values include timer and test/assertion overhead and allocator reuse. They do not measure text shaping, browser scheduling or cold allocation.

| Initialized glyphs | Reserved slots | Mean ns | p50 ns | p95 ns |
| --- | ---: | ---: | ---: | ---: |
| 1 | 16 | 108.8 | 83 | 84 |
| 1 | 65,536 | 227.3 | 167 | 209 |
| 4 | 16 | 102.7 | 42 | 84 |
| 4 | 65,536 | 114.8 | 84 | 125 |
| 16 | 16 | 149.2 | 125 | 125 |
| 16 | 65,536 | 254.2 | 209 | 250 |

The full native admission is therefore not the observed TypeScript cost class of tens of thousands of separately scheduled cell writes. Its 2 MiB maximum-capacity requirement per contextual workspace can still block if an individual or cumulative caller grant lacks capacity, and it can contribute memory pressure when multiple owners coexist. This probe cannot quantify those conditions or native browser wall time; exact target layout, actual grants, OS paging and live workspace overlap require the real compiled owner or guest instrumentation. A 16-slot native result is a comparison allocation only, not a safe production replacement: the logical maximum and exact-pointer contiguous publication contract remain as described in `font-native-growth-dec10.md`.

Production workspace SHA-256 at inspection: `cbc0d5ca9a1576afbe9591cf01133fe96078a6e70c63c55ff9526576bfd0e7ac`; shared ledger: `011a7395ea479b66b9d0c8e3b8a4f05b98259ec81b40278df597c15007cec2d0`; probe: `33fa0f617226c4d6f9dc52d148a0639926a459809f8b6a0d6d6e91c74ed8ad86`. Only the ticket probe was compiled with a direct pinned Rustc invoked through the light repo tool. No Cargo build or production source edit was made.
