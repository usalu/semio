# Release-pinned SVG text-path export

The inspected Draw export routes and cancellation evidence did not establish a new user-facing production defect with a reproducible controlled test. This ticket instead adds an independent browser acceptance probe for a previously untested export behavior: importing Draw's existing synthetic SVG text-on-path fixture and exporting it again through the real Draw SVG controls. The probe requires the exact release at direct preflight and browser boot, and checks it again after export.

The standalone XML oracle requires exactly one editable textPath with the original synthetic text, start offset and side, a local reference resolving to a defined path, and a nondegenerate simple baseline. Ajv validates the neutral expected fixture; JSDOM independently parses the original fixture. Tests reject changed text, wrong reference or offset, empty geometry and degenerate geometry. This is a structural, fixture-specific oracle: it does not prove rendered equivalence, matching absolute geometry, font fidelity, general SVG sanitization, PDF, cancellation or clipboard behavior.

Run 20261230T020831876Z-6344-ttoid2 passed four controlled tests including actual CLI refusal of preview and wrong version before Chromium launch; Node syntax check 20261230T020736308Z-73684-xy9dzw passed. No browser, product source edit or build was performed. The source-owned import and export journey, group/tree selector, actual exported bytes and release candidate remain to be verified in a mounted run.

From the repository root, with a running candidate server and a fresh ticket-generated output directory:

`repo tools exec --light node -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/pages-svg-textpath-dec30.mjs --serve http://127.0.0.1:PORT/ --locale en --release-version SHA256 --output ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/textpath-export`
