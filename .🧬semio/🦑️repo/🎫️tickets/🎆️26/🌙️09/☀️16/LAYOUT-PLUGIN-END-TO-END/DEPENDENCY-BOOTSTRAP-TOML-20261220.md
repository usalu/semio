# Dependency bootstrap TOML reader

The next managed Layout start found no locked dependency generation linked at the workspace root. During cold `repo dependencies ensure`, the sealed bootstrap tried to parse Cargo metadata with `@iarna/toml`, the same missing dependency it was preparing to install. Both the usual seal and explicit promotion reported the old sealed reader's missing module before launching the product.

The live exact-source metadata reader now uses the repository's portable TOML parser. The existing metadata size, depth, cancellation, and immutable-delivery checks still apply. The actual metadata parser body and portable implementation read all three neutral Cargo manifest and Cargo lock examples. Python `tomllib` independently matched every expected object. Bun run `20261220T114455630Z-76357-hj0r5t` and Python run `20261220T114426998Z-75942-9f1uvr` passed.

To bootstrap the existing seal, I verified the already locked `@iarna/toml@2.2.5` against its committed SHA-512 registry digest and extracted it under this ticket's generated directory. The scope was one `repo dependencies ensure` invocation via `NODE_PATH`. The seal advanced to the managed source-metadata scan. The product retry starts through the ordinary entry point with no extra module path once that dependency operation succeeds.
