# Hub glTF lock findings

`lockCheckV1` for `🌎️hub/Cargo.toml` reported seven findings. The live authored manifests confirm each reported relationship:

1. `semio-s-artifact-stdio-gltf-mutations` depends on `semio-s-artifact-stdio-gltf-mutations-mut-any-11`.
2. The corresponding material-rename `mut-any-11` package is missing from the hub lock.
3. `semio-s-artifact-stdio-gltf-mutations-mutations` also depends on `mut-any-11`.
4. `semio-s-artifact-stdio-gltf-editor` depends on `semio-s-artifact-stdio-gltf-examples`.
5. The same editor depends on `semio-s-artifact-stdio-gltf-viewer`.
6. The glTF examples package is missing from the hub lock.
7. The glTF viewer package is missing from the hub lock.

`preflightClosureV1` on `🌎️hub/🧩️compositions/🗄️stdio/🧩️dwg-owner/📦️packages/🦀️rust/Cargo.toml` returned 581 manifests, none under the glTF artifact and no absent manifests. The corresponding closure for `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️dwg-prototype/📦️packages/🦀️rust/Cargo.toml` returned 640 manifests, none under glTF and no absent manifests. These findings are hub workspace lock consistency issues, not glTF source dependencies in those selected DWG closures.

The repository claim service reports `🌎️hub/Cargo.lock` held by `01a2b2a3-7ed6-76e2-be2c-e3db87beccc0`. No lock changes were made for these findings; the lock owner should reconcile them against the live manifests.
