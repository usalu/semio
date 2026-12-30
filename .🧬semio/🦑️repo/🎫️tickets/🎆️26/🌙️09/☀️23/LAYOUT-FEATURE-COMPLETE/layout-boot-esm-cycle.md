# Layout boot ESM cycle

The staged React renderer and host ports both statically imported the emitted bootstrap chunk, while that chunk waited at top level for a dynamic renderer import. Chromium therefore remained on the loading screen with no plugin requests. The Layout entry now publishes a typed page-owned mount-and-usability promise without blocking module evaluation. The packed site loader explicitly awaits it and leaves other entry contracts unchanged. Pagehide and HMR cancel the readiness observer and retire the mounted owner; direct failures are reported through the document and console.

The readiness gate recognizes both root and descendant markers. Independent Rollup fixture reproduces the cyclic import graph and proves the non-top-level-awaited entry settles; focused readiness, usability and static boot suites pass (31 tests, 85 assertions; run 20261226T191403266Z-98066-n7cu8e). Full emitted Vite graph and Chromium smoke remain integration checks.
