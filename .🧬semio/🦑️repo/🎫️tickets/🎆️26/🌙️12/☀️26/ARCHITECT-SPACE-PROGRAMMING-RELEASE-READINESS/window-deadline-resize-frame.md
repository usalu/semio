# Window content inset resize deferral

The current observer watches the scroller and synchronously writes its padding. Resize deliveries now coalesce into one animation frame; the original layout-effect measurement and mutation-driven observation stay synchronous. Cleanup cancels pending work, restores original padding, and the callback refuses a retired ref or a scroller moved to another body.

The mounted jsdom test failed on synchronous resize padding before the change (20261228T183508765Z-71946-092b3i) and passes after it (20261228T183537636Z-73252-kamlou): initial layout, batching, latest geometry, moved element, cancellation, disconnect, restoration and late callback. This is not a WebKit browser run and does not establish that the overall ResizeObserver warning is fixed. Other observers were untouched.
