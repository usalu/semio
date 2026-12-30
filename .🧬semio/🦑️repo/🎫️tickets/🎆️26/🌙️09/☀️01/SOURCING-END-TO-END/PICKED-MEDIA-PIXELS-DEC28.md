# Picked media dimensions

Media ingestion exposes a synchronous optional first-chunk observation after signature admission. Picked media uses that same buffer for the existing JPEG EXIF descriptor and PNG or WebP dimensions; PNG/WebP receipts add pixels with width and height when the bounded header is complete and valid. A missing or malformed dimensions header does not fabricate pixels. No extra file slice or second read is needed, and the media manifest and digest identity remain unchanged.

The neutral dimensions fixture is checked against independently generated and decoded sharp PNG, VP8, VP8L and VP8X files, including every short header prefix, zero PNG dimensions and invalid RIFF extent. The picked receipt test checks its golden PNG metadata, one slice, bytes, cancellation and publication. Existing JPEG EXIF tests remain green. The combined repo-managed Bun run passed 57 tests and 447 assertions; no browser or native execution was performed.
