# Mounted pack source boundary

The document crate was reported at 282,211 source bytes against a 262,144-byte admission limit. The retained mounted pack module is an independent 25,637-byte implementation with no parent-module references. It now has its own crate and is re-exported at the original document API path; the implementation body is unchanged. The root workspace includes the crate, the nested framework workspace excludes it as it does the document crate, and the root lockfile names its dependencies.

The independent `@iarna/toml` check in `mounted-pack-boundary.mjs` verifies the fixture's byte arithmetic, original public re-export and all new manifest dependency paths. It estimates document source at 256,571 bytes, 5,573 below the limit, from the reported baseline. Root Cargo metadata with `--offline --locked --no-deps` lists both packages. This is not a compiler-ingress admission or typecheck; those require the release build. No large build was started.
