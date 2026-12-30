# Editor controls fixtures

Two missing direct imports under renderer `🧑‍🎨engine/🧪️tests/🎛️editor-controls` were newly authored from the consuming tests and current ownership contract. Peer reads of g1-m08, g1-m14, g1-m20 and g1-m11 did not provide either source. They are new neutral fixtures, not recovered bytes.

`ownership.json` contains 11 cases for active window routing, explicit left/right targets, editable and dialog targets, composition and already-handled Escape. `controls.json` specifies three sliders and a secondary owner `media:secondary`, distinct from the lifecycle fixture’s `media:main`. The media lifecycle test independently names Seek, Selection start and Selection end as its three expected sliders and checks the replacement owner after rerender.

Run `20261227T074626542Z-87096-qbax28` executed all 11 cases using the production `editorOwnsEscape` function with jsdom window event dispatch and passed; it also checked that the fixture owner differs from the lifecycle owner and the expected slider count is three. This does not execute the World3d marquee watcher or render the MediaTransportHost, and does not prove the actual browser lifecycle suite passes. No graph or Cargo build was run.

## Real React/jsdom transport boundary

The retained `media-lifecycle-harness.tsx` mounts the real MediaTransportHost and owner scope in React and jsdom, with a controlled media export port, URL API and media playback methods. Run `20261227T081152872Z-44414-qiipww` passed exact instance/output-port/document/revision submission, complete chunk draining, three labelled framed sliders, no autoplay, an explicit Play action, owner-switch replacement and old URL revocation, and unmount cleanup of the replacement URL. It emitted a Three.js multiple-instance warning. The media port and browser APIs were test doubles; this did not run a real browser, media decoding, or the full registered lifecycle suite.
