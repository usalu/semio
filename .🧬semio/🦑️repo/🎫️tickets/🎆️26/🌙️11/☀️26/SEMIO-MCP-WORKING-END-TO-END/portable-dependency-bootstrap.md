# Clean dependency bootstrap for the Semio gateway

The configured Semio launcher reached the retained server, then its catalog-dependent Note create failed. The package installer failed while loading `@iarna/toml` from the exact Source reader. The same failure occurred in the isolated native refresh and in candidate verification for the normal promotion command. Neither failed launcher reached model admission.

The exact Source reader now uses the repository's portable TOML parser. Its validation, bounded read, receipt, and source identity logic are unchanged. The native command graph no longer declares a dependency on the external TOML package for this path. Through the repo Node and Python wrappers, the portable parser and Python `tomllib` produced equal values for the workspace Cargo manifest, lock, Cargo configuration and toolchain manifest. Both rejected a duplicate dependency definition. The Bun wrapper itself still failed during its older implementation's external package lookup at that checkpoint.

The dependency image subsequently disappeared during work outside this ticket's ownership. No removal was requested by this ticket. The front-door heal owner still validated the exact locked bootstrap package versions and confirmed the package entry points resolve inside their confined directories. Passing that owner-validated modules directory through standard `NODE_PATH` for one ordinary `repo dependencies ensure` invocation allowed the installer to mount the real dependency image and begin scanning its store ownership. The stock Semio verification will relaunch after installation without this bootstrap environment.

## Touched source

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🧮️digest/📥️read/🟨️.mjs`

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs`

The ordinary installer finished with exit 0 in `20261220T112054481Z-14345-j13uky`. It adopted six locked JavaScript generations and installed the declared Python dependencies. The regular workspace paths for TOML, Ajv, and the MCP SDK resolve afterward. The ordinary candidate promotion also succeeded from the repaired clean-start path.

The focused exact TOML Source and extent suite passed two tests and 33 assertions in `20261220T113827657Z-32472-y0fzbc`. The neutral fixture checks Cargo manifest and lock values through the actual issued Source reader against Bun's parser and compares both raw hashes. It checks duplicate rejection with the portable and Bun parsers. The broader Source fixture originally wrote its ordinary test inventory into an unmounted managed path. Moving that fixture into a private ordinary directory advanced it through the inventory and lock checks. Its separate competing-child assertion then hit an original resource-loan deadline during concurrent recovery. No complete pass is reported for that broader fixture.

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🧮️digest/🧪️tests/🔣️.json`

`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🧮️digest/🧪️tests/🟦️.ts`
