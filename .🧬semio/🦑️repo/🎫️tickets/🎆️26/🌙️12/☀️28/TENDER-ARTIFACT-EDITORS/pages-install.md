# Pages installation checks

The [published folder](../../../../../../../../tender.semio-tech.com) needs all fifteen files in the [digest table](verification.md). The existing CNAME, README and .nojekyll remain in place. Eight new files were untracked and none ignored at verification time. Include app.webmanifest, worker.js, gaeb-order.schema.json, sia-replies.schema.json, sia-set.schema.json, pdf-renderer.js, pdf-worker.js and pdf-license.txt with the modified files. Missing assets can prevent installation of the offline cache. No changes were staged in Git or pushed.

## Installed file handling

The [association fixture](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/file-handlers.json) caught a missing .x86 registration. The manifest now advertises GAEB X80 through X87, GAEB, ONORM, ONLV, E1S, 01S, CRBX and Tendering. Chrome received a real exported order through a simulated launchQueue file handle with an uppercase .X86 extension. The import review displayed the expected contractor. This tests the application callback. Operating system registration and double-click routing depend on installation and platform support. Multi-part ZIP packages remain available through the application file picker.

The [paired-file workflow](native-authoring.md) also accepts a request and a proposal together. Generic XML and GAEB filenames use the declared exchange namespace for selection through the picker or drop target. The OS association list remains limited to the specific extensions.

## Offline access

The [Chrome check](verify-pages-scope.mjs) served the actual Pages folder at a subpath, verified the service worker scope and all fourteen cached URLs and disconnected the browser context. Tendering, GAEB, ÖNORM and SIA opened through their direct links while offline.

The [system check](verify-system-scope.mjs) used installed Firefox 162 and the system WebKit view against an identical build. It served the site at /tender/, returned HTTP 503 for all application resources after the first controlled load and exercised all four editor links in frames. Both passed. The initial Firefox harness lacked an explicit HTML content type on the test frame host. The repeat used an explicit type and a dedicated profile. These checks cover a local HTTP server on macOS. GitHub Pages and DNS remain untested.

## Independent offline installations

The [scope test](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/offline-scopes.mjs) reproduced deletion of an unrelated cache at worker activation. The cache key now includes the full service worker scope, encoded separately from the build digest. Chrome kept two installations on the same origin, with fourteen resources each, and a third unrelated cache. Both project sites opened the selected editor with the network disconnected. Project data remains origin-local and is independent of the static cache.

The staged file picker was also verified with the [native GAEB pairs](native-authoring.md) in Firefox and the system WebKit web view. The harness waited for dialog changes through DOM observation after fixed polling timed out in the background WebKit view.

## Launches during editing

The old handler discarded files received while a dialog was open or a save was in progress. The new handler retains the ordered handle groups in memory until the dialog closes and pending writes settle. It reads one selection at a time and presents each for review. Closing the app discards the queue. The original source files stay on disk.

The [regression](check-launch.mjs) failed on the previous build at First.X83. With the new build, Chrome 157, [Firefox 162 and the system WebKit view](verify-queued.mjs) reviewed First.X83 and Second.X83 with their respective X84 files in order after the active dialog closed. The latter harness initially read stale markup from a closed dialog. Its final selector checks only the open review. These are simulated callbacks. No OS handlers were installed. The manifest now includes .gaeb and .onorm. Generic .xml and .zip remain available through the picker.

The [installability check](verify-installable.mjs) checked the app through a fresh default Chrome session on a local HTTP subpath. Chrome 157 returned a decoded primary icon, no manifest errors and no installation errors for the existing SVG. The earlier [static audit](install-audit.md) identified raster fallback as a portability concern. This check supersedes its Chrome assumption. A persistent-profile harness timed out navigating and an incognito check reported incognito mode. The final check uses Chrome's regular temporary browser context. Chrome, Firefox and WebKit all passed the four offline editor entry points again.
