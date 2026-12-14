# Indexed House Curved Room and IFC2X3 First Material

2026-12-13 04:28 UTC

## Staged changes

- Replaced repeated full scans of directed wall edges with paid index insertion, removal and ordered lookup. The rank lookup counts live keys, including after tombstones are created, and quotes each page traversal. The cancellation phase advances in a separately paid turn after the point or range append. The original contour fallback remains intact.
- IFC Space profiles now use a writer-local paged index for short exact decimal point keys. The index follows the original point history and preserves the earliest ID, including decimal length, sign, scale, and exponent. Full exact comparison still handles decimals outside the compact key range. The source probe has a small funded-read and tombstone fixture.
- Staged a House fixture that advances under the original 64-work, one-retained-item budget through 907 curved points, verifies selected source coordinates and the 2.3 m extrusion, and runs IFC4 placement, profile, body, occurrence and retirement through `sp-b2` at #3243. The fixture has not executed.
- Staged all three paid IFC2X3 Clay Block groups after subcontexts. Common, thermal and authoring are represented at #14–24. The test drives those groups through the same writer. Fixed the common and thermal use of the current label-aware donor signature and verified that completed donor slots hold no label payload. The remaining materials, types, units, spatial data and elements still need complete schema-specific continuation.

## Verification

- IfcOpenShell verified all 908 curve references, including the closing reference, preserve the earliest exact compact-key point ID from 1,135 historical keys, independently in both pinned exports. Portable cases covered signed zero, dimensionality, distinct scale, explicit exponent and long-coefficient fallback.
- IfcOpenShell independently constructed and round-tripped all three IFC2X3 material groups and their eight typed values. This validates the independent expected structures, not a mounted Rust export. `20261213T042602528Z-8551-ptxo5q`
- The combined source passed digest and Rust syntax checks. The trust boundary for the numeric index includes an additional verified live preimage `21569015f221ab32c284ea778fe6406017e68aaf37afe7180b5c4facefa3c61e`. The indexed build still needs a measured run. In particular, output buffers need an adequate single allocation grant, and existing numeric mutation cursors' hidden paged traversal and rotations need work-budget verification. No Rust typecheck or runtime test was admitted.

## Exact source custody

Parent `house-bcf-all-openings-64-roof-space-scoped-product-fixture` at `e0866329719e2f4c36164d505ca2019973c8521d0f9ed0964c11d8f488ec0619`. Apply these deltas in order.

- `house-basement-space-profile-and-ifc2x3-world-delta` at `b7dbc24bbf415a61bd1981af84d5ea11c04039505805ff0f69d02198cbf1412c`
- `house-curved-room-input-and-repeated-space-delta` at `e7ac157355930b7f6ff7ea7526b9c7f9c79cf4ee1da68ee0e998bd63190f847e`
- `house-room-extent-and-ifc2x3-context-delta` at `9bd8d8e887a6d5faa09235eac3092f416340f66e44edff886d1a78722c9918a1`
- `house-curved-room-and-ifc2x3-type-frontier-delta` at `e36c195177d6300978694a65cb34456a8369f8eac4f47647b457daef5392f80f`
- `house-indexed-room-and-ifc2x3-material-groups-delta` at `fcdb343fd519d69b40379c395e27898e03586e4d28b6bf9acd2ae87bddc2465b`
- `house-ifc2x3-first-material-authoring-delta` at `d5551110c0bb86824789ceddb2f8adb147d1b2cc1f2d8560e55d35606a86ef71`
- `house-curved-space-funded-fixture-delta` at `60a6a8d24d9a0cfc202cd4d7c8e1b8075e830909256542520e370c335c117f40`

Verification covered 311 parent paths, one additional pinned framework preimage, 33 distinct changed Rust paths and 334 resulting paths. The original three differing live preimages remain in the hub lockfile and two OS inference files. This is a private source chain. The local g1-m15 store record still says retired. No shared product files were changed, services restarted or results published. `20261213T042756650Z-8753-p42et7`

## Runtime and completion

The fleet scheduler first returned HTTP 401 and the later query returned connection refused. No eligible source-matched runtime or bound compiler job was found. The local read-only sampler reported 3.13 GB raw free disk, 29,315 MiB swap, warning pressure, −2,821 MiB memory headroom and no project grants or waiters. `20261213T042756650Z-8754-hshj8y`

Next work remains the exact-source compile and mounted fixture with capacity, followed by the remaining IFC families and current cold graph completion. Hosted and WASM downloads, Office, Demo edit and reopen, same-current-run IFC GUID and BCF selection, installed Stdio, WGPU and production mount still have open current-runtime acceptance gates.
