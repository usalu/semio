# Native B-rep admission investigation

Shooting imports GLB bytes unchanged, including the root `SEMIO_brep` extension and its binary buffer view. Browser conversion also retains already-GLB bytes. The renderer's GLB decoder recognizes that extension. The native spatial-kernel GLB exporter can attach a certified B-rep payload.

The current certified payload version 1 serializes only edge curves and trim ranges. It does not serialize face surfaces, loops, or holes. Consequently it cannot supply exact curved-face visibility or hole topology to a CAD projection, and a new importer that converts native B-rep to an ordinary mesh would lose the required fidelity. A faithful implementation requires extending the shared certified B-rep representation and projection contract together, not merely admitting an additional extension.

Sources: `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️asset/🚚️interchange/🦀️.rs`; `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/📤️mesh-export/🧊️certified-payload/🦀️.rs`; `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🦴️glb-decode`.

## Attachment admission

Shooting's Rust GLB importer and the browser converter now validate an advertised `SEMIO_brep` buffer view against the renderer's structural limits: the index must exist and point to a nonempty, unstrided view of at most 262,144 bytes. A valid GLB remains byte-for-byte unchanged. Shared vectors cover malformed references and missing or invalid mesh fallback; Rust and TypeScript tests exercise them, with Three.js checking the accepted GLB's scene.

Targeted `repo test-rust` and `repo test-file` requests and a dry run remained pending without results for over three minutes and were canceled. Blocker g1-m21-744 records the delay.

The lightweight Vitest route with the renderer long configuration ran the new browser admission test: 1 passed, 41 skipped, exit 0. The test includes a Three.js GLTFLoader check. A separate isolated `repo cargo test` request completed generated-source prerequisites and is queued at the capacity ledger (13 requests ahead, approximately 2.7 GB short); no Rust result is available yet. The current interim site stage excludes this admission change; a later paired native browser component and converter stage is required.

The existing clean-drawing test passed against the real iconRenderPort in JSDOM: 1 passed, 43 filtered. The ticket’s `brep-browser.test.ts` exercises the same analytic edge coordinates through Chromium; it is queued under managed capacity (session 18227), with no result yet.
