# Hub Norm workspace repair

Added workspace dependencies for the eight existing Norm DIN 16798, DIN 4108, ISO 16757 and VDI 3805 editor and viewer crates in `🌎️hub/Cargo.toml`. Each path and crate name was checked against its authored manifest.

Before the change, `repo cargo --store=shared --configuration=prototype -- metadata --no-deps --format-version 1 --manifest-path 🌎️hub/Cargo.toml` failed because `semio-hub-norm-din16798-editor` was missing. The same command succeeded after the change. `repo limits 🌎️hub/Cargo.toml` separately reports stale Hub lockfile entries; this repair did not regenerate the lock.
