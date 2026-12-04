# Renderer Wasm Section Retention Audit — 2026-12-03

The original raw artifact recorded by `📓️wgpu-managed-workflow-2026-12-01.md` is absent from its recorded Cargo path. Its historical size was 149,676,584 bytes; that report records a 61,610,088-byte `name` custom section removed alone, and byte-for-byte verification of the remaining sections. The surviving derivative `codex-components-2026-12-01/wgpu-stripped.wasm` is 88,066,491 bytes and its freshly streamed SHA-256 is `6d99026b908f2d2c1f9f955f73a355936b665efbd6321862c5cf49e8f2327c0a`, matching the recorded witness. It is a historical artifact, not proof of current source freshness. Section lengths below are payload bytes, obtained by reading the header and section LEB lengths and seeking over payloads, with bounded 1 MiB reads only for hashing; the parser reached exactly EOF.

| Section | Payload bytes | Count where read |
| --- | ---: | ---: |
| code | 76,663,662 | 222,481 function bodies |
| data | 8,069,694 | 2 segments |
| `.debug_str` | 879,916 | |
| `__wasm_bindgen_unstable` | 681,374 | |
| `.debug_info` | 457,785 | |
| `.debug_line` | 340,782 | |
| element | 297,026 | 1 segment |
| export | 291,642 | 5,003 exports |
| function | 224,960 | 222,481 definitions |
| `.debug_ranges` | 108,398 | |
| import | 27,036 | 417 imports |
| `.debug_abbrev` | 16,515 | |
| type | 7,358 | 717 types |

Other payloads are each under 150 bytes. Code constitutes 87.1% of the stripped file and 51.2% of the original size, versus the original name section's 41.2%; data is 9.2% of the stripped file. The section totals exclude headers, so sizes differ slightly from the file totals. The large code section and 222,481 function definitions establish a substantial input workload; they do not measure retained IR bytes, reachability, peak allocation, or the fraction of IR removable while preserving behavior. The prior 5,190 MB stop on this exact stripped input demonstrates that reducing name bytes alone did not establish a viable peak.

The local managed and default Cargo registry source directories had no `walrus-*` or `wasm-bindgen-cli-support-*` source trees, so this audit cannot independently establish allocation lifetimes in the installed executable. The existing `wasm-bindgen-memory-audit.md` links the versioned upstream parser/emitter and records parallel parsing and collection of complete results: those facts support the causal hypothesis that the many decoded function bodies contribute to retained IR, but not a quantitative peak attribution. A possible semantic-preserving upstream improvement is to avoid concurrent duplicate per-function emission buffers by streaming or consuming results as emitted; output order, cross-function indices, transforms, and byte/runtime equivalence would require verification. The measured 76.7 MB serialized code is a workload bound, not a measured RAM saving, and neither this idea nor serial parsing is established as fitting the host. Compiler size optimization or LTO could reduce input code, but changes the issued compiler policy and has no measured output or peak here. No defensible measured peak reduction was identified, and no bindgen, compilation, admission change, or binary dump was performed.
