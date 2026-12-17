# Raster Launch from the Dashboard

The generated playground catalog already contained Raster with React on port 6060 and WebGPU on port 6160. The native dashboard inventory only consulted `SEMIO_PLUGIN_CATALOG`. A regular dashboard launch without that environment variable received an empty playground inventory.

The dashboard now resolves the selected workspace's declared playground publication. The command inventory publishes its initial results immediately and uses the existing catalog publisher on its discovery worker when the default publication is missing. An explicit catalog selection takes precedence.

Browser playgrounds use the repository's root playground command. The dev server starts under the dashboard's existing task supervisor, which captures output, manages stop and restart, and checks the declared local HTTP address before advertising readiness. The graph-based Raster target had failed during unrelated build-owner inference. The direct command advanced to build preparation.

## Verification

- The independent Ajv and TOML check passed. It matches the shared Raster launch fixture against the root dev command schema and Raster's authored app and ports.
- Rustfmt parsed the edited Rust files, and `git diff --check` passed. The native regression uses the same fixture to check search, launch arguments and readiness. Cargo could not admit the test suite within the host's available memory, and the fleet reported no idle worker.
- The live React probe advanced through catalog and session validation to the descriptor-emitter rebuild. Another Raster process held the shared product build lane. The verification probe was stopped while it waited, and HTTP readiness on port 6060 remains unverified.
