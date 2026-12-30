# Draw worker and stylesheet release freshness

A real Vite fixture showed that a stylesheet and a worker loaded with `?worker&url`, including its transitive dependency, were missing from the frontend witness. The same worker form is used for the plugin-registry worker in the application.

Both Draw React production Vite configurations now attach an observer to each worker build and the main bundle. The main bundle issues the shared witness after collecting worker sources. Directly transformed workspace CSS is recorded with its bytes at Vite's transform boundary. The release validators still check the exact emitted asset set. Tailwind scanner inputs and CSS files included solely by a preprocessor are outside this source observation boundary, as detailed in the [CSS and worker audit](draw-vite-css-workers-audit-dec30.md).

The new Vite fixture failed on the previous witness and then passed, with four focused Vite and pack tests green. A controlled candidate refused to issue its promotion receipt after any of three inputs changed during staging: an ordinary dependency, a stylesheet, and a worker dependency. The restored candidate passed independent inventory checks, temporary digest-pinned promotion, and installed-byte verification.

The [menu accessibility fix](menu-ids-dec30.md) makes compact and desktop trigger IDs distinct across shells and attaches the popup to its own trigger. Nine mounted tests passed. The isolated Vite witness compiled and verified the ten baseline Draw modules plus both changed menu source modules, with their other imports external.

The official local producers were still live in host memory admission. The actual Pages checkout remains at the previous preview. No full-browser result was produced by these controlled tests.
