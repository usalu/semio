# CAD lock replay recovery at 11:03 UTC

The hub lock had replayed to SHA-256 `bf8f0d4ab77410b93ae165bc0a23d82f3b833428c2597f06c1c2f746fcdb8b26`. It again omitted 40 split CAD package entries and carried four obsolete monolithic editor and viewer entries.

The replica lost store retained the exact earlier 08:51 guarded output at `.cache/f/lost/1798450494417-6c3a77afa873/Cargo.lock`. Its adjacent metadata names `🌎️hub/Cargo.lock`, origin `g1-m21` and HLC `1798450494417-000000-g1-m21`. The 3,004,289-byte file hashes to `dec9f2a3cb07faa7d4af235e25c0883e9d0e2678dbc1b42d5bfbdf3f66ee7be6`. The exact bytes were confirmed by runs `20261228T110316846Z-18315-37gufz` and `20261228T110326519Z-18800-frsfyx`.

The candidate matched all 43 selected package blocks byte for byte with this donor and preserved the 5,247 unrelated current blocks byte for byte. Bun and Iarna agreed on both complete TOML package models. Checks verified all 43 manifest package names, 780 declared path dependency edges and all 764 entries in the replacement blocks. The two DWG component graphs traverse 811 records with no missing referenced package. The read-only comparison is `20261228T110337668Z-19318-ifhmon`.

Under the existing lock claim, run `20261228T110353838Z-20065-7335e2` rechecked the current lock, workspace manifest and 43 member manifests before atomically installing 41 exact donor blocks and removing the four obsolete blocks. The immediate readback was SHA-256 `ad9a502bf1be89555a7a7c8cf986563a167b16442fc53b9000b1db6f52bf30f2`. Cargo compilation and managed immutable capture remain pending. No manifests changed and no second producer was started.
