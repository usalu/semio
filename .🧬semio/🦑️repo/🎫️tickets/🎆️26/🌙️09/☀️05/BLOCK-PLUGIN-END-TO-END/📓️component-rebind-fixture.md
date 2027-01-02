# Component rebind fixture recovery

Restored `component-rebind.json` exclusively from authenticated g1-m21 with exact test caller SHA `adaf245a4513d472654dcc4f0d54c3f99f34f4318076291cfe82b06aade8b296` and fixture SHA `6a3fc39b58aa3ecd3fdcea4d974cadcc0b6f38cbfe1901c28b699858a3d1bf72` (run `20270101T152405110Z-85643-j6jjoa`). Focused Vitest reached the next missing import `interleaved-upload.json` and ran no tests (`20270101T152411133Z-85998-csgzab`). That related fixture is present on the same matching peer; it was not modified in this scoped recovery.

The related `interleaved-upload.json` was then recovered exclusively from the same matching peer, SHA `c15a912807f5ffe65ae3ff4a8725c4deaf266482cf17b534da36dedffd787987`. Direct import scan found no other missing JSON. The correct Bun focused suite passed 12 tests and 319 assertions (`20270101T152540595Z-92166-yf3wfh`).
