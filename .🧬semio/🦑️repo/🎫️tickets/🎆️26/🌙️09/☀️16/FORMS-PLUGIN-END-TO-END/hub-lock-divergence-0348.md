# Hub lock divergence

Forms native run `20261227T030423867Z-68669-kyicls` exited 101 because `🌎️hub/Cargo.lock` would change under `--locked`; Cargo did not name the package. At inspection the lock SHA-256 was `1dd0281b7a7e9e576f9bd1dfc4d245a60d4cd30c0b62e8b112c85a80697d34cc`, modified at 03:03:23 UTC.

A concrete manifest/lock divergence is `semio-plugin-runtime-ops`: its current manifest declares the nonoptional `semio-framework-job-receiving` dependency, but the Hub lock package dependency list omits it (`20261227T034846607Z-83449-impjhp`). A bounded scan found other current transitive package edges differing from the lock; the simple scan does not reproduce Cargo feature resolution and does not prove which edge first triggered the error.

The previously successful canonical narrow refresh is `repo cargo --store=shared --configuration=release -- update --workspace --offline --manifest-path 🌎️hub/Cargo.toml`, followed by locked metadata. It resolves the complete workspace graph; inspect its changes alongside concurrent work. No lock or manifest was changed in this audit.
