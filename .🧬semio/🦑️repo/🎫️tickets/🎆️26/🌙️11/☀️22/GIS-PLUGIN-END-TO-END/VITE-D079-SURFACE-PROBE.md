# Retained Surface Through Vite

An isolated Chrome probe used the published Surface package under cut `d07961559575b4a8c165bed5ab695a4f954864f022b876bd6e61a691ce8c9365`. It checked the current `.semio-artifact.json` owner and the published JavaScript and WASM filenames, then started a real Vite server with strict filesystem serving and the selected-package allowlist helper. The generated JavaScript fetched its companion WASM from Vite's `/@fs/` route with HTTP 200. Chrome created a `MapSession`, attached its Canvas 2D renderer, reported it ready, and rendered a frame. A separate existing file outside the permitted roots returned HTTP 403.

The WASM was 11,393,135 bytes with SHA-256 `87958805690ec2326e216e07f321917850f5663c347c3ccb028d96c06c2b5a7a`. The probe ran with `repo capacity run --memory=768` and did not restart or change the ongoing preview. This verifies isolated package delivery and rendering, not the full GIS preview, tile fetching, or an end-to-end map frame.
