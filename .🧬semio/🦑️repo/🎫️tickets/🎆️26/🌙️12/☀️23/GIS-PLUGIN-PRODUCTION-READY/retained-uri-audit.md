# Retained URI inference audit

The captured Wasip2 release compile reported E0282 and E0283 at the glTF retained URI projection. The live source already declares the closure return type as `Result<&[u8], ValueError>`, which selects the intended error conversion. The glTF subtree contains no other `try_project` occurrence. Existing retained URI tests cover URI output and invalid buffer indices. No duplicate Cargo build was run; the active release recapture must verify the live tree.
