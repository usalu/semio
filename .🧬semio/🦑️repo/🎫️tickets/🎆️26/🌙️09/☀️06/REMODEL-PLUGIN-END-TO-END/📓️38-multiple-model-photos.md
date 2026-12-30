# Multiple photographs in Model

The packaged candidate 37 reopened the captured reconstruction and passed all four combinations of camera and photo visibility. Its Model published one photo plane in the photo-only view, so the new regression fixture failed at its requirement for several. The first run had zero page or console errors. The test data is in `🧪️multi-photo-planes.json` and the journey is in `📜️shot-workspace.mjs`.

Frames already downscales the appropriate part of the contact sheet. It now remembers the bounded PNG and JPEG encodings by immutable source identity and requested edge. The cache keeps 64 encodings and accepts up to 256 pixels on the longest side. Model reuses the largest cached size for each chosen asset, reuses the scene resource when the lens matches, and samples at most eight camera poses. A selected picture has its own pick target and stays in the sample. Looking through that camera removes its own plane so the other photos remain visible. Missing previews retain the existing single selected-photo behavior in the release build.

The cached path is an in-memory optimization. A photo from a sheet page never opened in this session may have no shared encoding. The durable thumbnail producer and retained binding route remain separate work. The release was staged on the existing verified source pin. The live path also uses valid durable thumbnails or bounded originals when present.

The local Pages checkout now has candidate 38. Its four main packed parts were independently compared with the installed audit before the old working copies were removed. The baseline regression result and published inventory are retained.

The native release component compiled in 4 minutes 6 seconds. The host memory warden stopped whole-module size optimization with three workers at 5,575 MB and with two workers at 5,605 MB. Both crossed its 4,915 MB cap. The retry uses Binaryen's moderate `-O1` profile, records the actual arguments in the optimization receipt, and retains the standard feature flags and browser compatibility probe. The latest-candidate private cache no longer keeps the raw components and duplicate Rust libraries from obsolete builds.

The independent `pngjs` decoder read the language-neutral 300 × 150 gallery source and confirmed all 45,000 RGBA pixels. The authored Rust integration test checks that a prepared preview can serve two recovered shots with distinct pick targets and a shared mesh resource. The live Rust suite still needs an admitted compiler lane.

Candidate 38 passed the negative-control journey after reopening the same saved reconstruction. It published eight distinct photo planes, each with a separate texture resource and pick target. With only Photos checked, the canvas rendered the images around the mesh. The camera-view control removed the selected image while the adjacent images stayed visible. The test switched back to orbit view, edited a camera position and undid the edit. The packaged and installed runs took 27.06 and 26.89 seconds, respectively, and recorded zero browser errors.

The installer verified 1,206 build-owned files and preserved the custom domain and README exactly. The installed audit has 1,208 files, 109,066,199 bytes and zero findings. Core SHA-256 is `5c2d0bea820bcc6968b4a822fd288919bb3e9aaf919b8c3bf40c4432c1c16460`. The moderate profile's packed core parts total 26,057,486 bytes, down from 30,030,695 bytes in candidate 37. The application was not committed or pushed.

An initial managed WebKit run crashed while opening the archive before Model became ready. It had opened the shell and accepted the file selection. The browser reported no JavaScript error identifying the cause. The Chromium installation is verified. WebKit archive reopening is still under investigation.

The installed candidate also passed the 390 × 844 Chromium touch journey for photo inclusion. The cold loopback startup reached a usable File menu in 4.98 seconds and transferred 35,983,215 response bytes. The reload reached the same point in 1.81 seconds. These are point measurements while the source build was running.
