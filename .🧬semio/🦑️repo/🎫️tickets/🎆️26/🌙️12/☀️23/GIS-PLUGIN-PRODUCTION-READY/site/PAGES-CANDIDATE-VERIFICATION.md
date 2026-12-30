# Pages candidate verification

The [verification launcher](tests/verify-pages.py) checks the assembled candidate before publication and runs the desktop editing, application shell, phone touch emulation and offline reopen suites sequentially under one capacity reservation. The launcher requires both Stdio and GIS manifests over HTTP with a matching version and the supplied browser channel. The offline checks verify both module assets are cached and reopen imported documents from the map and terrain with browser networking disabled. Standalone Stdio Markdown activation is a separate concern.

From the workspace, run the launcher against the candidate and keep its evidence under the ticket’s generated directory.

```sh
repo capacity run --memory=1024 --cpu=1 -- repo tools exec --light python -- -I '<ticket>/site/tests/verify-pages.py' '<candidate>' '<ticket>/🗑️generated/site/live-verification' --channel 28
```

The runner uses the same static HTTP handler as the separate browser tests. The desktop, shell and touch phases share a dynamically assigned server port and get separate fresh browser profiles. The independent offline phase starts its own server on two adjacent ports, 7482 and 7483 by default. An optional `--offline-port` selects the first port. A failed early browser phase does not suppress diagnostics from the remaining browser phases, and any failing phase fails the run.

## Verified launcher behavior

- Run `20261228T065039796Z-75530-4j9ue8` exercised the server on a dynamic port, served the map editor and the branded HTTP 404 response, and confirmed the launcher stopped at the expected Stdio HTTP 404 on the actual existing Pages checkout without creating the browser output folder.
- Run `20261228T065144857Z-79449-t8ep35` checked strict smoke first, all four browser phase commands, output directories, real HTTP access from the browser-phase fixture, removal of an inherited shell-suite filter and the Stdio cache option. A simulated desktop failure still ran the shell, touch and offline phases and produced a failing combined exit.
- Run `20261228T065707670Z-316-0wp0t0` verified the shared server's original HTTP 503 and abrupt disconnect modes and a successful recovery to HTTP 200. Separate runs passed all 10 assembly cases and all 17 landing, service-worker and page-lifetime cases. Both keyboard harnesses passed the Node syntax check after switching to Playwright's platform-specific shortcut modifier.
- Catalog run `20261228T070002663Z-10358-dwozl7` rendered the exact live GIS2D and GIS3D sessions with both plugins. The new check validates that GIS explicitly references the Stdio dependency and Stdio retains the Markdown activation event. The catalog check reads the projection and neither publishes it nor claims runtime activation.
- The HTTP smoke now streams each packaged gzip to its end, checks gzip integrity and checks the decompressed WebAssembly core header. The focused fixture initially failed for the missing integrity gate, then passed all five payload cases, including non-gzip data, an invalid Wasm header, a truncated gzip and a corrupt checksum. Node and V8 cross-checked core headers and gzip corruption. Run `20261228T070317924Z-19884-f3rp1u` verified all three real cores on the existing GIS-only Pages build over HTTP. The strict mode also checks the Stdio dependency remains on-demand.
- The current Pages tree has its static entry points, custom domain and `.nojekyll`; the read-only Git audit found no ignored files in the staged editor, shared asset, preview or plugin trees. The largest file is 33,600,819 bytes. Both real preview images depict the live editor output and visible controls.
- The full browser gate requires the actual assembled candidate and managed capacity. Physical mobile device coverage remains unverified.

The shell suite now selects German and English by accessible name, checks the selected language state on the landing page and checks the corresponding app labels before and after reload. The phone-size Chromium suite validates both variants' compact menu, including its accessible name, unobstructed hit target, expanded state after a touch and dismissal by a touch outside. Bun parsed both revised Playwright scripts successfully in run `20261228T104209972Z-16676-igijez`. Execution against the fresh release remains pending.

The desktop interactivity suite now records wall-clock time from navigation to its existing ready condition. Map opens first in a fresh browser context. Terrain opens next with the same profile and shared dependencies. The offline suite supplies a separate no-network reopen measurement. The timing instrumentation passed the Bun syntax check in run `20261228T105901907Z-6851-htsln7`.

At 13:05 UTC on December 28, the current Pages checkout was compared file-by-file to the previously assembled candidate. All 1,227 managed bytestrings matched the staged files, with no missing paths. The checkout also contained its README. Run `20261228T130547606Z-64054-ciump1` recorded the comparison. The fresh release has yet to replace this candidate.

## Launcher and offline audit, December 29

The launcher runs strict HTTP smoke with Stdio and the supplied channel before creating browser output, uses the same dynamically assigned IPv4 server for acceptance, shell and touch, removes inherited `ONLY`, and executes offline map and terrain with separate ports and `SEMIO_VERIFY_STDIO=1`. The offline script checks the cached descriptors and `.core.wasm.gz.bin` for each required component before network shutdown. The retained GIS baseline uses that suffix; assembly injects the runtime assets into the warmup script. The saved-document label matches the current English shell source. These observations do not establish that the fresh candidate runs.

Thirteen offline warmup and service-worker fixtures passed in run `20261229T171514277Z-65826-uveslq`; both offline and touch scripts passed Node syntax checks. No browser was started. No definite candidate-independent failure was established and no harness source was changed in this audit. The offline check verifies the saved-document count and cached component presence, not the semantic contents of the reopened document or successful Stdio activation. Its `localhost` URL depends on resolution reaching the server bound to `127.0.0.1`; this machine currently resolves IPv4 first, but the observation is not cross-platform verification. The touch suite uses Chromium CDP touch emulation and is not physical-device coverage.
