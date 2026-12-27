# Geometry provenance line endings

Twenty JSON inputs in ten geometry provenance checks match their original independently pinned SHA-256 values exactly when text line endings are rendered as CRLF. Tests now hash decoded UTF-8 JSON with explicit CRLF normalization through `pinnedTextHash`; the original hashes are unchanged. The helper also supports explicit LF for other text. Binary glTF, generated mesh words and other raw byte checks remain untouched.

The broad 4x3 I/O suite through `repo tools exec --light bun -- test` (receipt `20261226T230247644Z-24071-2mkcjr`) reports 1822 passed, 12 skipped, 18 failed. All affected JSON provenance checks pass. The remaining 16 primitive exact floating-point word failures and two direct triangulation failures are unrelated and need separate investigation; concurrent work changed the triangulation results during the run.
