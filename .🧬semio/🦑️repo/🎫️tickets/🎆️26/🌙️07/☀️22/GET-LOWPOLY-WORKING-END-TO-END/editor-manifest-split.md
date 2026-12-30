# Lowpoly editor manifest split

The editor app definition now belongs to the dedicated `semio-s-artifact-lowpoly-lowpoly-manifest` crate. The editor passes its existing configuration to that crate, avoiding a dependency cycle while retaining the public editor entry point and app definition.

Changed paths:

- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/🦀️.rs`
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️manifest/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.toml` and `Cargo.lock`
- `✏️s/Cargo.toml`

The scoped limits check measured the remaining editor at 250,999 of 262,144 bytes and 3,437 of 4,000 lines. The artifact lockfile was refreshed; an independent comparison showed all external package names, versions, sources and checksums unchanged. At 17:10 UTC the live editor root used the external manifest crate, retained the insert-example import, and did not mount the manifest file as an editor module. The scoped native check is queued behind managed memory admission; compilation has not yet been verified. Existing editor tests cover the app definition and its actions, labels and bindings.

Comparison against the sealed y source found the full 82,925-character builder body byte-identical after normalizing the single configuration argument substitution. The scoped check was cancelled while still waiting for managed memory, before any compiler was admitted, to leave capacity for the canonical release; it had already refreshed the lockfile.
