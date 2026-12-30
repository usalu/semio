# Installed milestone HTTP inventory

On December 27 at 07:30 UTC, the preview serving `/Users/ueli/Documents/pdf.semio-tech.com` returned HTTP 200 for all 241 projected site assets and the root index alias. Every route declared its expected content length and media type. A separate complete GET sweep independently streamed and SHA-256 checked all response bodies against the checkout deployment manifest. The distinct projected inventory was 120,546,938 bytes. The UTF-8 percent-encoded route names were distinct.

Both on-disk deployment verifiers also passed earlier in the same interval. The service remains the local preview. The official live Pages hostname requires the repository owner's commit and push. See [the milestone](POC-2026-12-27.md) and [the checkout verification](PAGES-INSTALLED-VERIFICATION.md).
