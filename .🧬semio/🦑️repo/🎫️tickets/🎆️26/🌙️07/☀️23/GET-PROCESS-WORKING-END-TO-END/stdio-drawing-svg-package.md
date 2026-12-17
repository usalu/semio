# Stdio drawing SVG package

The drawing export and stdio-semio workspace referenced an SVG serializer package whose manifest was absent in live source and in all three checked retained cuts. The actual SVG 1.1 serializer and tests were present. Added its package manifest using the workspace, version, library and dependency pattern of adjacent serializer owners, including the actual SVG, XML and framework imports. Restored the missing `semio_os_kernel as store` alias used by the source.

The focused language-neutral package fixture failed before the manifest existed and passed afterward under a 256 MB Repo grant (one test, 11 assertions). Admitted `cargo metadata --offline --locked --no-deps` for the stdio-semio workspace then succeeded with 202 packages and 202 members. This verifies manifest loading, not Rust compilation or the serializer behavior. No full build or active process was started.
