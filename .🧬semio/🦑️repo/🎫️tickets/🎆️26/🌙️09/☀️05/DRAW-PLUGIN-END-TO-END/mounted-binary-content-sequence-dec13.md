# Mounted late binary content sequence

`check-mounted-binary-content-sealed-dec13.py` compiles the complete staged mounted consumer, conversion, binary source, codecs, ledger, producer and draw suppression from the sealed `wgpu-mounted-canvas-raster-binary-content-dec13.zip` SHA-256 `437290a7d7c4bf94c3b555b74b4f868df7aef66f8cb0539c09ba73f5c3cce458` and its checked final dependency capture. It adds only a test observer of the active source progress; it does not change the archived decoder, JPEG MIME gate or mounted scheduler. The prepared input and draw containers, collector lease and acknowledgement endpoints are structural fixtures; `OriginalJobFixtureCaller` and retained effects are real.

The new sequence contains a valid PNG, a second PNG data URL with 400 valid Base64 bytes followed by a malformed quartet, and a valid PNG sibling. It observes 425 source bytes processed before failure, then checks that the bad key is gone from both main and overlay draw owners before local discard; the earlier producer remains, the later producer is admitted, and the fixture lease is acknowledged. Both outputs are closed with quoted grants. This witnesses the staged mounted scheduling path, not real scene-lease behavior, presentation, GPU pixels or browser workflow.

Run `20261213T201457872Z-24961-ghxwbq` exited zero. Rust emitted unused-import, private-interface and dead-code warnings from the extracted fixture. Test standard output:

```text
running 5 tests
test mounted_preserves_valid_before_and_after_content_discard ... ok
test mounted_rejects_bad_crc_then_valid_jpeg ... ok
test mounted_rejects_bad_crc_without_losing_valid_neighbors ... ok
test mounted_rejects_truncated_jpeg_then_valid_jpeg ... ok
test mounted_suppresses_late_malformed_base64_and_preserves_neighbors ... late source turns 956, source progress 425
ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
```

Earlier run `20261213T201408544Z-24268-o9l1uz` exercised the same scheduler from the JPEG-admitted archive plus the separately hash-pinned binary-content overlay; all five tests passed. The sealed rerun above is the stronger current result.
