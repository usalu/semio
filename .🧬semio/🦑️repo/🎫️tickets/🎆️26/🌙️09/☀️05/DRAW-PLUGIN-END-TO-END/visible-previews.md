# Visible document previews

The document library shares one IntersectionObserver across its thumbnail cells. A visible cell owns its preview read, per-document change subscription, and object URL; leaving invalidates pending reads and releases the subscription and URL. Environments without IntersectionObserver retain the previous eager behavior. Rows and keyboard navigation remain mounted.

The language-neutral visibility fixture specifies 100 rows, two visible previews and one pending stale preview. The mounted component test checks bounded reads, entry and exit, stale completion, reentry and URL revocation. The existing per-document publication test continues to cover update isolation and an out-of-order result.

Validation: the supported light React Vitest configuration passed the mounted component suite (26 tests). The ordinary `repo test-file` request waited for host memory and was cancelled as a duplicate; blocker g1-m10-1072 records the admission issue.
