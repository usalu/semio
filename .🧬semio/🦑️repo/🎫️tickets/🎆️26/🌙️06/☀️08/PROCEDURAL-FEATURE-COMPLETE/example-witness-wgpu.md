# Wgpu terminal publication consumers

`example-witness-wgpu.cjs` stages the shared TypeScript decoder and public re-export, Wgpu TypeScript validation before queuing ACKs, and native Wgpu page decoding/validation before its turn runner queues ACKs. Tagged malformed bodies and receiver mismatches refuse; raw UTF-8/empty cancellation and fault bodies retain their existing handling. Shared binary fixtures feed the TypeScript decoder, Wgpu drive and native full page packet tests.

The native bridge retains each full page and exact token in `ExchangeOutcome.typed_results` before ACK and passes it to its caller, but this path has no observed exact terminal-to-document-load join. The TypeScript Wgpu drive validates the body and ACKs it without retaining a terminal receipt; its separately owned document handoff and outcome receipt remain independent. It does not expose a consumer for an example-selection completion. Therefore these changes preserve transport but do not claim Wgpu has the browser selection publication guarantee; adding a Wgpu selection caller requires an activation-owned bounded join before ACK.

Both staged scripts passed unique-anchor checks and `web-tree-sitter` Rust parsing of their in-memory staged bytes: writer receipt `20261228T042541455Z-70437-mdyfbg`, Wgpu receipt `20261228T042541479Z-70436-19zpl8`. Parsing does not establish type correctness. No native compiler or fixture tests were run. The scripts must be applied with the other reader and sink in one coherent batch.

The shared decoder was transpiled in memory with TypeScript and passed the independent canonical byte cases for none, one, multiple, malformed and raw cancellation (receipt `20261228T042620468Z-71915-vny60e`). This is not a Wgpu integration test.
