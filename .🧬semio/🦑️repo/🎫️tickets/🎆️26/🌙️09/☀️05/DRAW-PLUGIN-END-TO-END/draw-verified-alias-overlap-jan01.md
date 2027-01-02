# Sharing verified Draw assets during cache publication

Two concurrent reads of equivalent published paths could download the same content twice. The transfer index was scoped to each pathname even after the first path had finished verifying and was only waiting on CacheStorage.

The worker still lets each pathname own its unverified fetch, including independent status and integrity failures. Once a transfer has verified its bytes, a matching complete content identity can reuse its body factory while the cache write is pending. The factory creates independent response bodies with the requested path's content type. Canceling the caller that started a transfer leaves another attached reader and its cache publication active. This uses the existing persistent cache format.

The neutral regression observed two transfers and two writes before the fix in `20270101T140030159Z-20149-il7qlp`. The updated alias and single-flight suites passed 16 tests in `20270101T140103109Z-27579-nm1zuc`. Chromium and WebKit observed one transfer and one CacheStorage publication after the first caller canceled in `20270101T140131018Z-33387-dh5aqs`.

The distribution suites passed 149 tests in `20270101T140131022Z-33386-sbyy9x`. The staged-worker suite passed 32 tests in `20270101T140154143Z-38161-blz9yp` and both browser HEAD checks passed in `20270101T140154135Z-38162-d2p5mr`. This improvement is scoped to the interval between verification and cache publication. It does not claim a cold-start time improvement for a complete application release.

At the latest chain check, the native production build remained in memory admission and the Rust regression continued compiling. The Pages checkout still served the preview (`20270101T140144080Z-35987-9e7khr`).
