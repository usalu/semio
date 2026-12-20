# Native Admission Crate Recovery

The g1-m02 authenticated admission source has SHA-256 `0b2b1be50ed635bf2db7154be093e496c82d156c608220336817152d111a695a`. Its only differences from the live root were the launcher-context crate import and visibility needed for the crate boundary. That exact root was restored. The live reinstall implementation contains newer flux and quiet-window handling than the peer and was retained. The CLI now reexports the admission crate under the existing caller name, and its manifest and root lock carry the direct dependency. No admission or signing checks were changed.

`repo limits --strict` passed for both admission and CLI manifests. The root lock parsed with Bun TOML and contains exactly one CLI dependency and one admission package. Independent contract-pin and compatibility fixture oracles both passed through `repo tools exec --light python`.

The scoped signed fixture child and browser evidence declaration typecheck passed on snapshot `fb56edd87c51`: two counted files, zero counted errors, 103 unrelated errors excluded. Five stale generated outputs were used; the tool reports its 4040 input files unchanged on the live tree at completion.
