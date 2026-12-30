# Funded baseline JPEG verification

The shared JPEG codec provides `JpegBaselineVerifier` through the existing JPEG decode module. It validates one canonical eight-bit JFIF Gray or ordered YCbCr baseline scan against intact original pages. It borrows the same 32-byte funded window as raster decoding, consumes the existing Huffman and restart state transitions, verifies pad bits and exact terminal EOI, and publishes only dimensions, color and encoded extent.

The specialized verifier skips coefficient, sample, transform and RGBA allocations. Each tested A4 Original allocated 5,696 fixed working bytes. Source pages remain in the original bounded owner. The decoder state is private to the verifier, so a caller cannot change the phase or cursor that grants completion.

`birth_demand` quotes admission and `demand` and `work_demand` quote one action. `advance` runs within the caller’s effect. `verified_baseline` returns the completed stamp. `source_return_demand` quotes a move into an empty controlled Original slot. Funded `return_baseline_source` returns the same pages after success or an ineligible profile. The caller must retire the small remaining verifier owner. Cancellation, corruption and incomplete input preserve controlled retirement and cannot hand out the source through this terminal handoff. EXIF, ICC, Adobe markers, progressive and four-component profiles can continue through the existing ordinary decoder with the returned pages.

Sharp independently decoded the distinct 2481 × 3508 red/green 4:2:0 and 4:4:4 inputs, grayscale and valid restart. It detected missing entropy and EOI. The strict verifier additionally refused trailing bytes, a wrong numbered restart that Sharp tolerated, and noncanonical pad bits. The native harness checked the original backing pointer and all bytes on return, refusal under reduced funding, cancellation during entropy, zero reconstructed pixels, and paid terminal retirement. Its seven ordinary baseline, progressive and restart controls still matched the repository’s independent reference samples. Repo runs `20261227T154826459Z-55466-b2ugel` and `20261227T155141267Z-67861-cyedbl`.

The framework companion now includes `jpeg_decoding::tests::baseline_verification::jpeg_baseline_verifies_restart_and_returns_its_exact_original`. The mounted companion was staged and parsed. The isolated test compiled the real JPEG package against its cached native dependencies and exercised the verifier directly. The [live Layout PDF JPEG route](./pdf-jpeg-original.md) now uses this capability.

## Reproduction

```sh
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE'
OUT="$TICKET/🗑️generated/jpeg-baseline-fixtures"
repo tools exec --light --language=en node -- "$TICKET/jpeg-baseline-neutral.mjs" "$OUT"
repo tools exec --light --language=en python3 -- "$TICKET/jpeg-baseline-native.py" "$TICKET" "$OUT"
```
