# Same-owner PNG row replay

The live PNG decoder now offers `PngDecodeJob::begin_paged_row_replay` for a completely validated paged row pass. It checks terminal decoder integrity and transfer funding before moving anything. The replay retains the same immutable encoded pages and the original decode state. Only after the previous state is terminal-empty can the replay admit a new decoder over those pages, under the same encoded-byte, pixel, chunk, and row limits.

The transfer allocates no new output or encoded backing. Denied transfer or admission leaves the current owner intact. The replay can be retired before admission, which closes both the earlier decoder and the encoded pages. After admission the second decoder owns the pages and retires them with its scratch allocation. CRC or Adler corruption and cancellation prevent replay admission from the affected pass.

Layout remains responsible for its existing Store-bound BLAKE3 proof before decoding. The replay neither reopens the host source nor copies or mutates verified pages. The PDF writer still needs to connect this capability to the image and soft-mask streams and hold publication until both finish. Layout image caps and PDF output were outside this component change.

## Verification

- All 11 mounted native tests passed by compiling the live PNG crate against a coherent warm native dependency cache. Repo run `20261227T131905400Z-68752-ctso61`.
- Tests compare exact backing addresses across two separate encoded fragments. They also cover insufficient transfer and admission grants, successful two-pass pixel equality, rejection on final Adler failure, cancellation before handoff and during the second pass, and complete retirement if the handoff is never consumed.
- Sharp matched the stripe and transparency pixels and zlib rejected the independent corruption. Repo run `20261227T131840098Z-67219-275znj`. The [row target note](bounded-png-row-target.md) contains the fixture and oracle command.

```sh
repo test-rust --language=en \
  semio-framework-pixels-png::png_decoding::row_target_tests::png_paged_row_replay_waits_for_retirement_and_preserves_original_pages \
  semio-framework-pixels-png::png_decoding::row_target_tests::png_paged_row_replay_retires_corrupt_cancelled_and_unconsumed_paths
```
