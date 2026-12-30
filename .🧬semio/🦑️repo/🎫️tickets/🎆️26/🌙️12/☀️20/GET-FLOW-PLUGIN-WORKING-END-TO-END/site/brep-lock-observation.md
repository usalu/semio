# BREP schema offline lock observation

The temporary Note capture warned that Hub lock settlement could not select semio-s-artifact-stdio-semio-brep-schema from the shared registry; it then reused managed cut d92e02334fea and continued, so the warning is not yet a terminal build failure.

That package has an authored local manifest at ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📦️packages/🦀️rust/Cargo.toml, present both live and in d92e02334fea. The BREP facade, viewer, IO and examples and Block hubs name local path dependencies. Hub Cargo.lock records the package without a registry source. The actual dependency edge or temporary lock-settlement representation that asked for registry resolution was not identified; a network grant or registry publication should not be assumed to be the correct repair. No source, lockfile, compiler or capture operation was changed.

## Actual feature refusal

The terminal Hub lock diagnostic established that Block hubs requests semio-s-artifact-stdio-semio-brep-schema/owned-receiving, while that schema package has no feature declaration. Its local BREP snapshot dependency declares owned-receiving and forwards it to semio-base/geometry-owned-receiving; semio-base owns that latter feature. Drawing snapshot enables the base feature directly and model snapshot uses a distinct owned-receiving-measurement feature. A bounded scan of authored s Cargo manifests found Block hubs as the sole exact caller of the missing schema feature (20261228T063822140Z-73529-pd0sg5). The repair is being handled by a separate owner; this audit made no edit or build.
