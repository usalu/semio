# Replica Native Build Dependencies

Launcher build run `20261213T222009720Z-48661-06xbhd` failed while compiling the replica-native build script. Its path-mounted attestation source uses the internal framework hash crate and `serde_json`; the native manifest listed both as runtime dependencies but not as build dependencies.

The native manifest now declares matching build dependencies. Its TOML parses and both build entries match the existing runtime entries. No Cargo build was run. The same build log also reports a separate unresolved replica-engine checkpoint symbol, which was outside this change.

The later run `20261213T222704333Z-64352-qdgiw0` reported missing publication functions and numeric policy in the native crate root. The root now mounts the existing publication module, exports the functions used by its callers, and reads publication settings from the existing schema. The original module and its tests were not changed; compile and behavioral verification remain outstanding.
