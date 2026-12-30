# Nest release output audit, 2026-12-28

Read-only verification of the existing destination `/Users/ueli/Documents/nest.semio-tech.com` used `nest-release/verify.py` with the source and wasm hashes read from that same destination receipt. It passed both routes and three optimized WebAssembly cores. The receipt source digest is `86f94183edcbe32ee5726ea3f64578dc3dab2e89b211380b3009fcf7c0769fd4`, and the wasm digest is `02a80eecbcd90b109c5243e8891527c8f023b6f0eb234f17bcbbb178ffff148f`. Because the expected hashes came from the artifact itself, this establishes internal integrity only, not current-source provenance. The source digest also differs from the prior successful recorded component cut `56bdf373d8dc8e07ac4b0843bba1726ed524b2e3b9e020cef99c0cf8a533def4`; neither is proof of the current source.

The verifier independently checks route resources, component-to-browser receipt binding, transpiled-to-optimized core inventory, and decompressed core hashes. For a new candidate, supply the independently accepted current component source digest and wasm SHA-256, then perform browser acceptance before delivery. The script requires both hashes; the older handoff report describes an obsolete single-hash invocation.

The former `nest-release-round.sh` called `nest-after-component.sh`, which invokes the legacy `nest-site-build.sh`: that script uses `~/.rb/nest`, applies an external copy patch, calls Vite directly, and calls `assemble.py` without its required site-definition argument. It cannot be treated as the official current-source release path. The current handoff report identifies stock `local-site-session` and `build-local-site` producers and requires current component/browser receipts first. No build, cleanup, publication, or destination write was attempted.

## Guarded current-source invocation

`nest-release-round.sh` now refuses to run. Before invoking the commands below, establish an independently accepted current-source component and browser receipt, confirm the managed state root and session paths for this machine, and unset `S_HUB_URL`. These are explicit release gates; do not infer acceptance from the existing destination. The component entry point is `repo components describe nest --profile release --facet browser --snapshot-sources`.

From the repository root, after those gates have passed, the documented producer syntax is:

```sh
repo '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📜️script.ts' local-site-session nest2d
repo '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📜️script.ts' local-site-session nest3d
SEMIO_PLUGIN_CATALOG="$STATE_ROOT/b/p/m/browser/release/static-sites/nest2d/session" repo '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts' build-local-site nest2d react release
SEMIO_PLUGIN_CATALOG="$STATE_ROOT/b/p/m/browser/release/static-sites/nest3d/session" repo '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts' build-local-site nest3d react release
```

Set `STATE_ROOT` to the verified managed state root; the prior host used `/Volumes/SemioBuild/state`. These commands build, and were not run during this audit. Assemble only verified fresh outputs with `nest-release/assemble.py BUILD_2D BUILD_3D STAGE SITE_DEFINITION`, then verify the stage with `nest-release/verify.py SITE EXPECTED_COMPONENT_SOURCE_DIGEST EXPECTED_COMPONENT_SHA256 BUILD_2D BUILD_3D`, with both expected values independently accepted. The last two arguments are the corresponding accepted managed 2D and 3D browser output roots used for assembly. Browser acceptance and authorized delivery follow that comparison.

## Mounted route check

After provenance verification and assembly, run the mounted smoke check from the repository root. The host can use installed Chrome via the optional site-specific browser-channel setting, or the provisioned Playwright browser by omitting the setting.

```sh
NEST_BROWSER_CHANNEL=chrome repo tools exec --light bun -- "$TICKET_ROOT/nest-release/mount-smoke.mjs" "$STAGE" "$EXPECTED_COMPONENT_SOURCE_DIGEST" "$EXPECTED_COMPONENT_SHA256" "$BUILD_2D" "$BUILD_3D"
```

The smoke check verifies both expected digests before opening either route. It selects the inventory, Parts and Layout tabs, requires a mounted canvas and a successful optimized WebAssembly resource request, and saves route screenshots under the ticket’s generated directory. Its gate rejected an older local package during the negative check. Interactive acceptance remains separate and follows the checks in [nest-interaction-acceptance-matrix.md](nest-interaction-acceptance-matrix.md).

## Browser asset comparison

Publication rewrites the component loader after transpilation. The verifier compares staged HTML module entries and every published JavaScript and stylesheet byte with the independently accepted post-transform managed build roots, and refuses conflicting shared files. The expected roots must come from the current managed browser build. Comparing bytes cannot establish the source freshness of those roots by itself. Each mounted route now uses an isolated browser context and must load an optimized WebAssembly core.
