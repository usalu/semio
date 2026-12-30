# Cold PNG Adam7 bounds: ticket candidate

The cold blocking PNG decoder checks its 16,777,216-pixel ceiling only after opening the scanline decoder. The current Adam7 constructor concatenates IDAT, inflates it completely and creates RGBA rows during that open. This leaves the parsed IHDR ceiling too late for that work. The candidate is ticket-only; no product source or retained rendering path was changed.

## Proposed seam

At the point immediately after IHDR has been parsed in PngScanlineDecoder::from_vec, compute checked width × height and enforce a pixel limit supplied by the caller. Compute the exact unfiltered raw extent using parsed color type, bit depth and Adam7 geometry: skip empty passes, sum each pass height times one filter byte plus its packed row size, using checked arithmetic throughout. For noninterlaced images the same calculation has one pass. The blocking codec would pass its existing pixel limit; existing unrelated callers can retain their existing policy explicitly. The ticket candidate is png-adam7-cold-bound.rs, with the exact source transformation in png-adam7-cold-check.py.

For Adam7, pass this exact raw extent into a bounded variant of the existing pixels batch zlib inflater. Preflight every stored block, literal and backreference before extending output, preserve zlib header and Adler checks, and reject a completed stream whose output length differs from the computed extent. The prototype uses try_reserve_exact on the expected extent and reports allocation refusal. The existing framework streaming inflater is not a drop-in for this claim: its cold mode retains expanding output history, and its convenience bound is checked after an emitted byte. This is a narrow cold path design, not paid/paged decoding.

## Evidence

Run 20261228T163926081Z-22950-r1fbec: native original and candidate extracted from the live decoder were compiled and compared across 12 valid cases; both were also compiled as pinned nightly wasm32-wasip2 metadata (not executed in WASI). The cases file png-adam7-cold-cases.json specifies dimensions, interlace, sample layout and independent expected raw extent. Python zlib recompressed each fixture at levels 0, 1 and 9 and split IDAT into 11-byte chunks. These exercised first-block stored, fixed and dynamic DEFLATE types. The original and candidate output matched Pillow byte-for-byte, and MuPDF matched after accounting for its premultiplied transparent RGB. The fixtures include Sharp-generated Adam7 RGBA, 1×1 empty-pass geometry and indexed 2-bit transparent pixels, plus Pillow-generated regular RGBA. PNG CRCs and decompression were independently checked with Python zlib.

For every case, the candidate accepted exact pixel and raw policy bounds, rejected one-short policy bounds before entering Adam7 construction, and accepted exact / rejected one-short inflation limits. The data are ordinary valid images; this is a policy-bound test, not a resource-exhaustion reproduction. png-adam7-cold-driver.rs is a small shim around extracted production code and actual framework source for noninterlaced inflation; it is not a linked product integration test.

## Remaining limits

- The input slice constructor still clones the compressed input before IHDR admission; the existing blocking codec checks compressed input length first. IDAT concatenation still allocates separately after admission.
- Expected raw extent bounds logical output bytes, not allocator capacity or aggregate memory. Accepted dimensions may still require large raw and RGBA allocations; allocation and row construction remain synchronous and are not grant-accounted, cancellable or paged.
- The default constructor has no pixel policy unless its caller supplies one. Mounting must update both blocking entry points and consider other callers deliberately; a stricter global policy was not inferred.
- One-short tests prove the candidate seam and checks under this shim, not physical allocation measurements or an authenticated effect. Actual Rust product integration, malformed-input coverage beyond these valid samples, existing test suite and WASI execution remain unverified.
- Retained PDF decode, export, browser handoff and release readiness are outside this proof. No source was mounted and no Cargo build was launched.
