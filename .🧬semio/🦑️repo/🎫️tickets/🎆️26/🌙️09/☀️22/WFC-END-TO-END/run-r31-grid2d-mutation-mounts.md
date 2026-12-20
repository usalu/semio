# Grid2D Mutation Owner Mounts

Browser run 20261220T211520670Z-96143-j90rn7 passed source admission and storage admission, then emitted E0432 in the Grid2D inference mirror: create-tile owner lacked change_tile_symmetry. Its consumers also reexport change_solver, which was absent from the same owner. Neither mutation has its own Rust package.

Restored the existing symmetry and solver component, diff and inverse source mounts in the canonical create-tile mirror, keeping the rule mutations in their dedicated existing owner. No source was duplicated and no manifest changed. The fixture failed for each absent module, then passed with nine assertions (20261220T220604050Z-27569-0wd3dq). The actual WASI source walker measured 30 files and 51,887 bytes (20261220T220609038Z-27815-wkmhi0), below the 32-file limit. Scoped repo limits has zero over and reports the host test closure at exactly 32 of 32 files. A fresh compiler run remains necessary.
