# Signed fleet key performance

The later adaptive implementation and current routing policy are recorded in [Adaptive Signed Fleet Key Comparison](./native-fleet-key-adaptive.md). This report records the earlier buffered-worker baseline.

The Rust fleet key worker now uses a bounded buffered decoder from the shared schema validator. The decoder uses Pack's existing lexer and ordered value types, bounds input bytes and collection depth and size, rejects duplicate members and trailing data, and checks cancellation during decoding. The Rust worker still verifies the advertised SHA-256 before decoding and uses the same compiled closed schema, validation traversal, and report projection. The allocation-accounted Pack cursor continues to serve the Original-owned decode path.

The unconditional key-worker enablement was removed from the launcher. Ordinary fleet status continues through the current signed retained reader. The optimized worker remains available through the existing explicit native binding. A live ordinary CLI probe confirmed that the signed key source ran without a native-worker marker.

## What cost CPU time

The independent phase replay used a 1,042,446-byte body from the same signed corpus below. Before the fix, the allocation-accounted Pack parse alone took 247.58 ms median. Parse plus schema validation took 257.84 ms median. Optimizing whole-string anchored repetition cut 24,000 cancellable digest-pattern checks from 6.95 to 2.28 ms median. That change improved the matcher but left full raw JSON decoding as the dominant cost.

The bounded decoder removes the per-scalar allocation accounting from a frame already held under the subprocess's byte limit. The shared lexer now copies ordinary string runs directly and keeps the existing escape decoder for the remaining text.

## Buffered release-optimization replay

A private cache requiring real fleet signatures rejected unsigned requests. Its owned client uploaded and fetched two exact 1,042,446-byte JSON bodies. The same held response buffers supplied every measurement. Both workers also produced their complete expected output in direct subprocess runs. All variants returned two origins, 400 common units, 22 differences, and the same canonical comparison.

Ten interleaved runs per variant, after two warmup rounds, yielded these elapsed times. The worker times include subprocess creation, IPC and validation. The focused compiler was the pinned July 20 nightly with optimization and the existing release artifacts.

| Variant | Median | Middle 50% | Observed range |
| --- | ---: | ---: | ---: |
| Retained signed reader | 8.547 ms | 8.373–8.832 ms | 7.787–9.504 ms |
| Previous Rust worker | 435.926 ms | 431.072–444.288 ms | 427.891–453.688 ms |
| Buffered Rust worker | 32.754 ms | 32.159–33.231 ms | 31.711–33.799 ms |

The new Rust worker lowered median latency by 13.3×. It still took about 3.8× as long as the retained path on this buffered workload. The existing live store advertised 16 digests during the fresh capture attempt and returned no readable bodies. The populated timing therefore uses a private signed replay, with no network in the timed interval.

## Verification

The exact focused native executable is SHA-256 `f8ee288fb72dc8f93a98be9f65fd2f42a211883d897890aa979edd99310d7f53`. Two decoder tests match the same neutral corpus against the existing Pack cursor and serde_json, and exercise depth, entry, byte, duplicate and cancellation bounds. Thirty-one Rust pattern vectors passed and the independent Ajv suite made 62 matching assertions. Thirteen fleet and worker-report tests exercise signed content, digest rejection, schema and IPC bounds, cancellation, and existing report output.

The audited Windows MSVC source closures of Pack JSON, the validator, and the native report passed existing limits at 260,380, 109,776 and 40,342 bytes respectively. The full public frontend was not relinked in this slice. An unrelated CLI build-script source overage and missing cached help generation were reported separately.

[Signed balanced replay](./bench-signed-key-replay.ts) · [CPU phase probe](./bench-key-validator.rs) · [Pinned focused build](./compile-fleet-key-samples.py)
