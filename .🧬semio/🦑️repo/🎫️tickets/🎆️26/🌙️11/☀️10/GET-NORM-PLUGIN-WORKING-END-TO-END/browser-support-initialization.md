# Browser Describe Support Initialization

`components describe --facet browser` planned component passes without the browser-support job used by the full release pipeline. Its browser stage opened a genuine `browser-support:preview2` artifact reader and failed when the release vendor manifest did not exist. Prototype playground setup calls the canonical `SupportScript` before component publication.

Describe now uses the same canonical support owner under its Original before owner preparation and before compiler or product custody, only for the browser facet. The existing support publisher stages vendor shims and shard worker through issued artifact destination authority; no marker is fabricated. A support failure stops preparation and compilation. Existing write-mode describe and pinned component snapshot behavior remain.

Schema-validated neutral cases compare operation order to SQLite, cover model and browser facets and fail-closed sequencing, and verify the actual describe route invokes the support owner. The focused live-tree test passed 9 tests and 79 assertions. The test mocks support and does not perform product writes; the separately launched support job exercises actual publication.
