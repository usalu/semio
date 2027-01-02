# Natural file chooser capability filtering

A requested wildcard token previously reached the real browser file picker unchanged whenever the action recognized any one media type with that prefix. An image action admitting PNG, JPEG and SVG would therefore expose image formats it cannot import. A mixed filter also retained duplicate MIME tokens.

The shared shell now expands wildcards to recognized MIME types and their declared extensions, so platforms can filter by either. Concrete compatible MIME and extension tokens keep their existing order, duplicates are removed, and an incompatible or unknown filter falls back to the action's stated extensions. The model-picker MIME supplement remains tied to its declaration. The native natural picker already uses declared extensions. Draw's existing raw raster picker and natural stream capability are unchanged by this change; no codec or WebP admission is added.

Seven language-neutral fixture rows cover Draw's natural image set, another action declaring WebP, unsupported precise MIME types, mixed case/whitespace, duplicate tokens, model filters, and unknown wildcard prefixes. Four rows failed against the earlier implementation in 20270101T144002792Z-84637-6ccwjg. All 14 natural file action tests passed in 20270101T144027068Z-94556-2t65yg. The real Chromium and WebKit chooser tests in 20270101T144107719Z-11017-d61a7v verified the actual input's accept value for all seven rows and terminal empty selections. Existing picker activation and offered-file checks passed in each engine as part of the same suite.

The current native Draw regression retry is live as 20270101T143733255Z-7550-680cpk. The native production run, frontend, signed acceptance and local promotion are also live, with native waiting for capacity. The Pages checkout still contains the pinned preview.

## Capacity action at 14:42 UTC

The official local scoped collector dry run 1a583f15a164 (20270101T144113393Z-13525-qlqotf) identified four stranded Bun process entries. The requested live collection 818c5dcc20a1 timed out while waiting for its result, then authoritative status 20270101T144240437Z-46443-27v0zs confirmed it completed and freed 520,192,000 bytes. It kept the 13 owner-live, five protected-kind and two granted entries. No run was restarted on the timeout. The subsequent scheduler sample 20270101T144240430Z-46444-wh41n6 had 4,865 MB reported available and −994 MB budget headroom after reserved and charged memory. Draw's production queue and separate native regression were still alive.

The final extension-plus-MIME filter version passed all 14 Bun cases in 20270101T144325606Z-60310-2ek446 and both real browser picker cases in 20270101T144334992Z-63690-r8sp7x. All nine adjacent file intake lifecycle tests passed in 20270101T144258786Z-52496-uibhth.
