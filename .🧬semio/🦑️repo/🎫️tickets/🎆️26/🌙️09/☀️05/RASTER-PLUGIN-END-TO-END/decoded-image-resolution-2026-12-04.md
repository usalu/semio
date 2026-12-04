# Decoded Image Composition

The schema subpath is exported by the owning stdio-semio package. The composition test is in the separate ✏️s Bun workspace, which already declares both workspace dependencies. Installing its existing lock with `repo tools exec --cwd=✏️s bun -- install --frozen-lockfile` restored package links without changing dependency declarations or locks.

The three decoded-image content IDs were stale. The native contract hashes fields in order, prefixing each with its unsigned 64-bit little-endian byte length, using SHA-256 and the first eight digest bytes. The composition test implements that contract. An independent Python hashlib and struct calculation matched the existing native content-hash fixture 6a5b078c041617b1 and yielded 5ef3e8eb2c43ecdb, 07529c1f15e813e1 and f53fed55c3d0f7d1 for the decoded-image cases. The fixture IDs were corrected accordingly.

The native companion test is `semio-s-artifact-raster-raster-tests`, filtered by `decoded_image_assets_preserve_every_field_without_a_carrier`. The Rust `repo test-file --dry-run` route incorrectly selects raster-raster-model rather than the companion package; explicit `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-raster-raster-tests --lib decoded_image_assets_preserve_every_field_without_a_carrier` selects the test.

Both composition files passed through the normal `repo test-file` entry point: seven tests and 28 assertions, zero failures or skips. The companion native test remains part of the parent run.
