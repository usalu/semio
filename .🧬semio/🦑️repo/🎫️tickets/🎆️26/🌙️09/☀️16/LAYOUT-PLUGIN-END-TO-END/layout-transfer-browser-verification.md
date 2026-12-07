# Layout STEP and IDML browser verification

The `editor-transfer` journey opens the Demo artifact in Chromium, addresses Page 1 on Blueprint, and runs Export STEP and Export IDML through the application command palette. It verifies the downloads and compares the underlying page and frame identities before and after the commands. The managed runner gives this mode a separate output directory and clears inherited mode flags from other journeys. It is selectable with `SEMIO_JOURNEY_DRIVERS=editor-transfer` using the existing source- and byte-verified browser runner. The five previously queued journeys retain their existing managed invocation.

The STEP check requires an AP214 Part 21 envelope with unique entity IDs, the selected page's named polyline and its expected text annotation. This browser-side check covers the selected Demo observations. The underlying Rust codec suite already declares a third-party STEP reader for broader format validation. The IDML check uses fflate and JSDOM to resolve design-map references and verify the Demo name, editable page count, editable story text, styles and graphics resources.

Eight neutral oracle cases passed, including corrupted STEP header, geometry and IDs, a truncated STEP file, and an IDML package with a missing story. Python generated the IDML fixtures independently of the Layout encoder. Node syntax verification and a managed multi-driver plan passed. The new journey still awaits a published browser artifact. The current-branch independent steputils probe is queued behind managed machine capacity.

The independent `layout-step-independent.py` verifier ran successfully with the repo-managed steputils 0.1 package and found the fixture's authored polyline and annotation. It is also ready to run against the browser download.
