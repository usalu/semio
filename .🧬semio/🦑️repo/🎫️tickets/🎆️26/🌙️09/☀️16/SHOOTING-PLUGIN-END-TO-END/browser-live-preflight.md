# Browser activation preflight

The current browser probes wait for the serving URL announced by the relevant owned launcher, then require the Shooting-ready marker before exercising the app. No current browser startup failure was established in this source audit; the live React guest compile had not yet published a browser origin, so a new direct browser trace is still required.

The React export probe assumes the selected example has two shots. The WGPU probe explicitly selects `example=base-icon`, whereas the React probe inherits the launch environment and does not specify an example. The current Shooting composition places `base-icon` first, and the boot-example fixture specifies the first registered example as the absent-selection default. When interpreting a React probe failure, check the selected example and `SEMIO_DEFAULT_EXAMPLE` before attributing a two-shot mismatch to startup.

The Shooting entry checks the selected plugin and composes the format catalog before booting the framework OS. Its declared catalog limits include 2 MiB, 512 rows, 4,096 edges, 65,536 work units and a 30-second deadline. A failure at this boundary should be distinguished from failure after the ready marker; the export probe records console output, notices, DOM and a screenshot on failure.

The base mesh exists in the nested metabolism collection. Its public mesh URL and Vite transport path are deliberately different: the mesh transport helper rewrites the catalog URL to the path used by the mesh collection middleware. The existing middleware test covers the rewritten base-mesh route. The difference alone is not evidence of a missing asset.

Evidence: ticket-local `run-browser-when-ready.mjs`, `browser-export-probe.mjs`, and `browser-wgpu-probe.mjs`; Shooting dev entry and composition catalog; the boot-example fixture; metabolism mesh catalog; mesh transport helper and Vite mesh-collection middleware.
