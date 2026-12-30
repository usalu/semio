# Packed launch and WebKit verification

The published December 25 Pages receipt contains a 182,883,497-byte Office WASM core distributed as 27,734,128 bytes across four gzip parts. Managed WebKit crashed in three full-app runs during boot or viewer workbook import. It separately compiled that same receipt-pinned core in a module worker in 840 ms and instantiated its actual JCO component and WASI imports in 1,113 ms. The latter returned ten guest interface names. These probes exclude bare compilation and instantiation as sufficient causes. The full-app crash remains open as blocker `g1-m11-981` and needs a fresh receipt run.

Current source's three worksheet frame and real-wheel cases passed in WebKit. The progressive JPEG fixture decoded to its expected dimensions and pixel in both managed WebKit and Chromium. The fixtures launch the managed browsers without an operating system-specific executable path. The full-page accessibility runner no longer requests clipboard privileges that it does not exercise. The WebKit accessibility retry then reached the published app's startup crash. These isolated checks do not replace the candidate matrix.

The packed browser loader used to forward decoded bytes beyond the published payload size before reporting corruption at end of stream. The new neutral cases compare against an independent zlib inflation. The red case forwarded 6,041 bytes under a 6,040-byte manifest in `20261228T073432354Z-59509-cx36ln`. The loader now rejects the overrun before forwarding the offending chunk and still rejects truncated streams at the end. Corrupted input cannot trigger its collected compiler fallback. All 20 packed-loader tests passed in `20261228T073455833Z-60524-qjnbbz`, including resume, cache, cancellation and fallback cases. The six browser entry points resolved through 2,077 files in `20261228T073455833Z-60525-uhtzmc`.

The macOS log records an XPC termination of the managed WebKit content process at the accessibility crash, preceded by GPU process IOSurface ownership errors. The test did not establish the underlying cause. See `20261228T073852021Z-68820-dnm2e7`.

The rich-preview journey now keeps startup and its viewer readiness checks inside the import verdict. A startup crash cannot turn a passed independent fixture into a second, failed fixture result, and a failed screenshot cannot hide the original error. Its twelve-case discovery and receipt guard still pass in `20261228T075737396Z-45112-t5d7vy`.

## December 28 11:54 UTC Firefox launch check

The pinned setup had completed successfully before both minimal Firefox checks. Playwright's pinned Nightly build 1555 exited before creating a page when Bun launched its default temporary profile. The same browser exited with the same “Could not find profile folder” message from pinned Node.js 24.22.3 using an explicitly created persistent profile. That profile was removed after the attempt. Neither invocation opened the site or loaded a workbook. Firefox remains unverified on this machine. Chromium stays the primary Pages matrix browser, and the fresh WebKit application retry remains pending.

## December 28 12:05 UTC Firefox launch recovery

On macOS 27.3.1 the pinned Firefox 157 starts when its child process uses an isolated application-data home. Creating the standard directories before launch avoids protected-delete ACLs on the generated scratch tree. The first launch test reached a real page, then exposed those ACLs during cleanup. The next cleanup test showed that Playwright emits its disconnect event while Firefox can still write profile directories. The shared harness now removes the isolated home after the awaited browser close. Its German-page smoke passed with no browser fault and no leftover home. No browser pin or host permission changed. [Playwright issue](https://github.com/microsoft/playwright/issues/42768) [Mozilla fix](https://bugzilla.mozilla.org/show_bug.cgi?id=2060476)

The production scroll reveal helper passed all three neutral vectors in pinned Chromium 156, Firefox 157 and WebKit 27.2 with real browser layout. The full XLSX Firefox and WebKit journeys require the managed candidate.
