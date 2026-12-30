# Pages source verification

On 2026-12-28, a read-only GitHub Pages API query for `usalu/note.semio-tech.com` returned `status: built`, `build_type: legacy`, and source branch `⛳wip`, path `/`. This verifies the current Pages configuration, not the contents of any pending release or a future deployment.

The local Pages checkout is on `⛳wip`, with a clean porcelain status and upstream configured as `origin/⛳wip`. Its separate `main` branch tracks `origin/main`; this does not establish that Pages publishes from `main`. The checkout has no `.github` directory. No Git, remote, or Pages settings were changed.

## Prototype identity comparison

On 2026-12-28, the installed `site-release.json` parsed identically to `HEAD:site-release.json` in the local Pages checkout (HEAD `96fef1ba89d7f834331918581c96ef978112d939`). Both identify profile `prototype` and artifact `ee1d483a4a379b860f6b849a501811100d6ed5a9b7582118af681a7fd0e3cd04`. A no-cache HTTPS read of the public `https://note.semio-tech.com/site-release.json` returned HTTP 200 and the same complete parsed manifest and identity. This compares manifests only; it does not independently hash or verify all served asset bytes.

A separate HTTPS check compared the complete public index and release identity with the checkout and confirmed the requested browser JavaScript entry returned 200 with a JavaScript content type (20261228T085530115Z-36213-jl1f7s). This verifies live delivery of the entry and identity, alongside the local full inventory check.

The later public recheck at 10:39 CET on December 28 again matched the prototype manifest and complete index and received 200 for its browser entry (20261228T093915537Z-88324-sl9g3h). The local independent inventory check passed for all 183 responses in 20261228T093915537Z-88323-um8w8i.

## Public boot asset transport

At 17:16 CET on December 28, three direct HTTPS byte-range requests matched the first 4,096 checkout bytes and reported the exact object extent. The 24,222,072-byte compressed Note core returned `application/octet-stream` with gzip magic, the 823,703-byte glue module returned `application/javascript`, and the 4,722,517-byte browser editor engine returned `application/wasm`. Each returned HTTP 206 with a 600-second public cache lifetime. This checks the deployed prototype transport and MIME handling. The bounded probe did not download complete objects (`20261228T161648823Z-83372-2v13s7`).

At 17:49 CET the full HTTPS bodies of all three compressed Note cores matched the installed checkout’s SHA-256 digests and exact extents. The independent stream held at most 64 KiB of input per read, and stored no download. The deployed index and release manifest still identified the same prototype (20261228T164942886Z-86241-43lnvq and 20261228T164927535Z-84469-4d9xm9).
