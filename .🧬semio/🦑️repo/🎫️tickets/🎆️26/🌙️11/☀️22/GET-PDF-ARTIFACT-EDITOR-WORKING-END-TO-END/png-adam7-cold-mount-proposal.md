# Review proposal: cold Adam7 bounds

The proposed patch is png-adam7-cold-proposal.patch, generated from current source by png-adam7-cold-patch.py. Run the script with --check to verify that the stored proposal still matches every live source seam; it only reads product files and does not apply the patch. Run 20261228T164640840Z-67481-2jewk0 passed this check. The patch also proposes one existing repository unit test in pixels/🧪️tests/🔬️unit/🦀️.rs.

The owned decoder takes the caller ceiling and clamps it to its private 16,777,216 limit; the unchanged borrowed signature supplies that limit. The only observed product owned caller, PDF page-picture::image_source, passes PICTURE_SOURCE_PIXELS (4,194,304). The cap is checked against the IHDR actually parsed by the decoder before entering eager Adam7 construction, independently of the PDF first-header preflight. IHDR must be the first chunk and cannot recur, including after IDAT.

The Adam7-only helper sums checked packed row extents, skipping empty passes. Bounded inflate checks stored, literal and backreference output before writing; it uses fallible incremental reservation rather than allocating the nominal raw extent up front, and requires exact final raw size. The existing zlib_decompress wrapper remains necessary: both public codec adapters and an existing unit test call it.

Run 20261228T164555857Z-63014-bsn4cf compiled native and pinned Wasip2 metadata extracted source shims and tested 12 independently encoded and recompressed valid images, with Python zlib, Pillow and MuPDF. Tests also cover an actual limited owned decoder at exact and one-short pixel caps, first and repeated IHDR cases on either side of IDAT, and a tiny synthetic file carrying an over-PDF-limit header whose rejection occurs before Adam7 construction. Stored, fixed and dynamic first-block DEFLATE types occurred. Raw-limit one-short checks are harness tests of the bounded inflater; production does not expose a generic raw policy.

The evidence does not typecheck the linked packages, execute Wasip2, run the proposed repository unit test, or exercise the PDF native effect topology. The complete independent fixture and output details, plus remaining compressed input copy, aggregate memory, cancellation and paging limitations, are in png-adam7-cold-bound-proof.md. The proposed output cap is logical bytes, not a physical allocation grant. No source was mounted and no Cargo build was launched.

## Mount

The exact proposal matched live source and was mounted in 20261228T164821583Z-78187-lgu5ng. The fallible reservation statements were aligned with their branches. PDF now passes its existing 4,194,304-pixel policy into the owned codec, where the actual first and sole IHDR is checked before eager interlaced reconstruction. The independent mounted-source rerun and linked product/candidate are separate verification. Rel46 still had zero compiler starts immediately after mounting.

## Mounted verification

After the reviewed mount at 16:48:21 UTC, run 20261228T164849091Z-81009-8ff3ny passed png-adam7-cold-mounted-check.py --mounted and the updated png-cold-owned-check.py --mounted --page using extracted live production functions and the pre-mount extracted baseline driver saved under 🗑️generated. The mounted check used the live bounded deflate, scanline and codec source and verified the PDF call and constant; only the observer instrumentation and scaffolding are injected. The twelve cases and policy checks described above passed with Python zlib, Pillow and MuPDF, native execution and pinned Wasip2 metadata compilation.

The mounted PDF source has const PICTURE_SOURCE_PIXELS: u64 = 4 * 1024 * 1024 and calls decode_png_owned(data, PICTURE_SOURCE_PIXELS as usize). The owned codec clamps that argument to private MAXIMUM_BLOCKING_PNG_PIXELS = 16_777_216 and the constructor checks parsed width × height before Adam7 construction. The separate owned/page harness decoded a 257×259 image against Pillow/MuPDF, checked four page-source cases and refused output allocation; observed compressed-input-sized allocations were one for the saved baseline and zero for the mounted owned path on this fixture.

This remains extraction-and-shim evidence. It does not claim linked package tests, actual effect accounting, Wasip2 execution, or browser end-to-end operation. The pre-mount extracted baseline is temporary evidence under the ticket generated folder.

The exact mounted rerun 20261228T164849091Z-81009-8ff3ny passed 12 valid split-IDAT cases against the saved original, Python zlib, Pillow and MuPDF. It covered the exact and one-short inputs, first/duplicate IHDR, and the actual PDF path through the 4,194,304-pixel policy. The revised cold owned/PDF source witness conserved the copied compressed buffer and passed four page-source cases. Native and pinned WASI metadata passed. The linked codec repository unit test and executed WASI/browser are pending.

## Actual WASI runtime

Run 20261228T165952281Z-48661-5gi6hi executed both the saved pre-bound extracted baseline and the exact live mounted decoder as wasm32-wasip2 command components using the already installed Jco Preview 2 runtime. Both components passed all twelve fixtures, with expected RGBA bytes embedded from independent Pillow output and cross-checked against MuPDF after its transparent-pixel premultiplication. Python zlib recompression and CRC checking covered stored, fixed and dynamic first-block DEFLATE types. Embedded fixtures required no preopened filesystem.

The mounted component accepted exact pixel and Adam7 raw extents, rejected a one-short pixel cap before interlaced construction, and rejected one-short raw output at the bounded inflater; the harness also checked the independently calculated one-short raw policy. Baseline and mounted each matched the same independent pixel oracle on WASI. This is runtime execution of extracted code with local type/ownership scaffolding, not linked original-effect integration, browser export or physical allocation/retirement proof. The pinned compiler and existing Jco were used directly; no installation, Cargo build or product edit occurred.

The independent mounted baseline and bounded decoder also executed in actual Jco/WASI over all 12 cases at 20261228T165952281Z-48661-5gi6hi. Pillow and MuPDF pixel comparisons, zlib stored/fixed/dynamic samples and exact/one-short admission all passed. This closes the isolated runtime evidence gap, not linked PDF or browser acceptance.
