# OS Dev Configuration Graph

The Vite configuration imported deployment data through an entry that also installed the published-page fetch wrapper. That wrapper has no effect in the Node config process, but its two browser modules were included in the config parse and watch graph. The original graph had 41 modules against the unchanged limit of 40.

Deployment data now has a side-effect-free owner at `📦️deployment/📋️data/🟦️.ts`. The existing deployment entry still imports the published-page installer and reexports the same data owner, preserving initialization for all existing browser and worker consumers. The Node Vite config imports the data owner directly. The graph fixture requires the data owner and excludes the browser-only modules while preserving every previously required path.

Before implementation the strengthened graph checks failed for the browser modules, missing data owner and 41-module bound; Bun's independent graph also failed the new required owner. After implementation the full config and source-closure suites passed 66 tests, including the esbuild parsed-graph bound and Bun's independent resolver. The deployment inventory suite passed 14 tests, including a bundled browser-entry regression verifying the first CDN and subpath fetches, and its existing schema and generated-inventory checks.

The snapshot-based `repo test-file` run exceeded its 15-second process budget during transform; the direct run of the same suite completed successfully. The canonical WGPU generator closure and Worker digest recheck passed separately, with the same digest before and after the split. No generated WGPU artifacts were changed here.

The focused `repo typecheck --local` did not complete: after snapshotting it reported five stale generated outputs and attempted to invoke their owning builds. It was stopped before proceeding with those broader builds; no typecheck result is claimed.
