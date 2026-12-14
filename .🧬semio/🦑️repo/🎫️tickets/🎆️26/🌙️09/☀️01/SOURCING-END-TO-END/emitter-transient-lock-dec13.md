# Declaration emission transient dependency

The canonical declaration-emission manifest declares a direct unconditional path dependency on semio-plugin-window-transient. Its source publicly reexports EphemeralWrite from window_transient; that module and its EphemeralWrite export are public and not feature-gated. The adjacent WindowConfigMutation import is likewise exported by its declared package. No further definite compile mismatch was found in that small API.

Root, S and Hub lock rows already named the unique transient package. The standalone XLSX lock contained both packages but omitted that dependency edge; the ticket tomllib check failed on that lock before the one-edge correction and passed afterward. An independent @iarna/toml parse confirmed all four rows and the scoped emitter manifest limits check passed. No build was started; this does not prove a Rust compiler verdict.
