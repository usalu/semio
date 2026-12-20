# Natural Publication Media Dependency

Native run `raster-native-1600.log` reported unresolved document-media references in natural publication. By inspection the live owning manifest already included the correct path dependency, which resolves to the actual media package; it was added concurrently before this investigation. The captured React cut `dce9fc284229` contains neither reference nor dependency and does not have this exact failure.

Added the single missing `semio-plugin-document-media` dependency edge to the existing `semio-plugin-instance-natural-publication` package blocks in `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock` and `✏️s/🔌️plugins/🖨️raster/🏭️bridge/Cargo.lock`. Both changes were re-read before writing and parsed with Python TOML in runs `20261220T163232709Z-96185-w07d8l` and `20261220T163251234Z-96703-6vt3dq`. Root lock already had the edge; numerous unrelated workspace locks remain stale. No compiler was run; managed retry is required.

The same exact path-only edge was subsequently added to `✏️s/Cargo.lock` and `🌎️hub/Cargo.lock`, both with both local package entries present; TOML parsing and unique edge checks passed in run `20261220T163309797Z-97144-bt8giu`. Other nested lockfiles were not changed because their applicability and complete transitive state were not established.
