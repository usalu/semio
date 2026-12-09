# Layout Browser Verification — 2026-12-09

The existing `browser-react-journey.mjs` verifies frame creation, undo and redo, text editing, SVG/PNG geometry, PDF text, archive export and import into a new owner after deliberately diverging the original. It checks restored page identities and restored text. It has not yet been rerun in this session.

`repo show projects` failed because this host has no sealed workspace graph. A targeted route test and project query were cancelled after remaining incomplete for more than a minute. `repo components describe layout --profile prototype --facet browser` waited on the source snapshot lock, fell back to the live tree, waited for memory, then waited on graph slice inference; it was cancelled to avoid competing with playground startup.

`SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground layout react prototype` passed source admission and refreshed the generated catalogue (75 plugin crates, 158 playgrounds). It completed Cargo synchronization for `semio-hub-layout-component` and remains in startup; no browser test result is claimed yet. This policy allows stale components, so even a successful browser run must be tied to the served component identity before it proves current source.
