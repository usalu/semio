# Adaptive Signed Fleet Key Comparison

The public Rust launcher enables adaptive key comparison for the fleet status backend. It selects the Rust report worker once the current signed cache response yields six distinct bodies and at least 6,000,000 bytes. It keeps short and sparse batches on the retained reader. Both paths use the same signed scheduler metadata and cache observations. A failed native attempt reuses the bytes or absence already observed in that request. Each distinct digest causes one GET. The worker verifies every admitted body's SHA-256, applies the closed schema, and publishes only after all frame checks complete.

## CPU and transport

The initial 1,042,446-byte specimen spent a median 10.398 ms in generic schema traversal, 4.302 ms in bounded decoding, 0.434 ms in SHA-256, and 0.016 ms in compiling the body schema. Loading the generated contract cost 2.189 ms through the general parser and 0.064 ms through the bounded decoder. An independent drain through the production subprocess observer took 2.924 ms median for startup alone and 3.262 ms with two bodies piped, with middle-half intervals of 2.608–3.268 and 2.991–3.652 ms respectively. The major avoidable cost was repeated schema traversal across component-map values.

The validator now uses the compiled pattern directly for uniform string maps. It preserves member order, node accounting, type and pattern diagnostics, and cancellation. The worker validates independent bodies in a scoped pool bounded by the authored limit, selected body count, and available CPUs. Comparison merges matching component columns in one pass. Arbitrarily ordered columns and missing components continue through the general comparison. The map decoder also rejects duplicates with a single member lookup. On the final focused build, the same body took a median 0.740 ms to validate, 2.495 ms to decode, and 0.410 ms to hash. Process startup and decoding now account for the largest remaining costs in the small-batch path.

## Signed GET timings

The private cache rejected unsigned requests and served the exact signed bodies in every timed run. Each variant completed ten interleaved measured runs after two warmup rounds. Figures are elapsed median and middle 50%, in milliseconds. All runs preserved 400 common units and 22 differences. The replay verified one GET per digest and identical canonical comparison across implementations.

| Distinct bodies | Retained | Adaptive | Adaptive routing |
| ---: | ---: | ---: | --- |
| 2 | 10.68 [10.57–11.57] | 10.90 [10.67–11.47] | Retained |
| 6 | 29.87 [28.37–31.64] | 25.12 [21.15–25.87] | Rust |
| 8 | 37.20 [35.28–40.03] | 27.80 [26.65–29.67] | Rust |
| 12 | 52.17 [50.52–61.16] | 36.50 [34.86–41.23] | Rust |

The improvement in the signed key comparison ranged from 16% to 30% above the threshold. In the separate two-body buffered case, forcing the Rust worker still took about 13.17 ms versus 9.21 ms for retained. Small batches retain the measured faster path. The exact focused native executable is SHA-256 `9717e277e70edc5777c189092e202a3ff82c1b594fbd03defa698a40541f01a2`, built using the pinned July 20 nightly, `-O` and existing release artifacts.

## Fleet status command

The actual fleet CLI handler queried a signature-gated private scheduler and cache over loopback. The fixture published both endpoint facts using the repository fleet publisher, refused an unsigned scheduler GET, and exercised `fleet status --section=fleet --json` through its production readers and output validator. All 12 adaptive runs accepted the Rust worker's output. Every run in both modes returned the exact key projection SHA-256 `2e66e832547c70bc3286e5c9577bf5bc2b2555b2f2ae1631f5b09030f2437b8d`. The command also returned live cache counters, which changed as its own requests were served.

Whole-command time was tied in this sample. Retained measured 389.32 ms [381.82–405.60] and adaptive measured 389.53 ms [378.85–396.32]. The paired retained-minus-adaptive median was 8.99 ms [−5.50–13.18]. Both spent several hundred milliseconds in the signed HTTP and concurrent cache-status phase. The measured improvement applies to the signed key comparison itself. The full command result does not establish a general fleet status speedup.

Six official-seed process invocations on the real checkout returned status 0. Three explicit adaptive invocations reached the key dispatch path. The live store yielded no readable key projection during this probe, so all positive native output evidence comes from the signed private scheduler fixture. The full release launcher was not relinked in this slice.

## Verification

- 14 fleet tests passed, including SQLite comparison, digest mismatch, malformed input, missing samples, sparse adaptive fallback, single fetch, cancellation, and terminal-frame bounds.
- Three independent Rust tests passed for the bounded decoder and optimized schema walk. The neutral string-map corpus also passed Ajv, with 90 total assertions across the two selected pattern tests.
- The scoped TypeScript compiler reported no errors in the changed files. Diagnostics in imported storage, SDK, invocation, ready-service, bootstrap, and preflight code kept that check from passing as a whole.
- The pinned MSVC source audit inspected 355 compilation units with no source excess or missing generated inputs. The CLI library used 187 files, 3,127,855 bytes, and 17,898 active lines. The report library used 4 files and 42,566 bytes. Pack JSON used 17 files and 260,683 bytes. This was a source audit. Runtime measurements ran on macOS ARM64.

[Signed replay and whole-command fixture](./bench-signed-key-replay.ts) · [Subprocess transport probe](./bench-key-transport.ts) · [Buffered phase probe](./bench-key-buffered-stages.rs) · [Official seed probe](./verify-signed-key-public.py) · [Earlier buffered baseline](./native-fleet-key-performance.md)
