# Draw library Save browser activation

The library now requests a destination during the Save gesture and prepares the archive after selection. The browser file adapter discards picker results that arrive after cancellation. Preparation stays cancellable up to the write boundary. The download path remains available when the native picker is unavailable or cannot open.

A local Playwright probe exercised the actual browser file adapter in the pinned Chromium 156.0.8078.4. The page received a trusted button click, checked the real navigator.userActivation state, and held preparation until that state expired. With the new order, the instrumented picker was called while activation was live and the selected destination received the exact bytes after expiry. In a separate browser context, the old order called the picker after expiry. The test picker rejected that call and the browser delivered the same exact bytes through the download fallback. The probe did not open an OS Save dialog. It ran in `20261230T190712797Z-2138-f2sxag`.

The mounted and adjacent suites passed 115 tests, and the browser file adapter passed 12 tests including cancellation and late picker resolution. See the [implementation report](draw-library-save-activation-fix-dec30.md).

The independent Pages source policy now requires both the browser file adapter and the library file adapter. It passed three tests covering omitted and stale sources in `20261230T190757459Z-48047-c4ldx2`. An isolated Vite build followed the actual DocumentLibrary import edges to both adapters and verified the recorded byte counts and hashes in `20261230T190757465Z-48046-bm1y2k`. Other imports in that Vite probe were stubbed.

The native and frontend build jobs, stage, acceptance, and promotion were confirmed live in `20261230T190813116Z-63146-46j0n9`. The Pages checkout still contains the preview. Neither the Chromium probe nor the focused release checks establishes production-candidate behavior.
