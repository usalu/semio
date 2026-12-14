# Mixed Catalog Schema and Held Source Boundary — 13 December

The retained singleton materialization callback now carries its actual held Host source `{root,digest}`. Mixed staging checks both root and digest against its enclosing held source before copying singleton or group files. This is a transient same-Host check; it does not mint a singleton witness or make the durable pointer evidence of a source cut. The ordinary retained publication passes the same source root to its unchanged qualification path.

The canonical trusted-catalog schema now defines the already-referenced `TrustedBundleGroupedPackageV1` and `TrustedBundleMixedV1` shapes. They follow the existing Rust and TypeScript grouped records, external group transport, closed singleton record and profile shapes. A mixed bundle requires version 5, bounded nonempty profile/package lists, exactly one package shape per entry and at least one group; unknown fields, missing group witness/evidence, invalid group source digest and malformed optional creation targets are refused. This schema checks data shape only; the Rust checked candidate, physical assets, real witness, source claim and publisher remain separate authority gates. It does not activate the unmounted native mixed loader or prove singleton cut provenance.

Production paths changed: `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts`, its `🧩️mixed/📦️staging/🟦️.ts`, and `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json`. Tests and neutral vectors reside beside the mixed staging and mixed-bundle owners.

Validation: the source guard test was red against the old root-only string handoff, then passed all four root/digest cases against the actual staging guard with independent SQLite (9 assertions). The broader mixed staging test initially could not load because the schema definition was absent; after the schema fix it passed 27 assertions including three mismatched-cut cases. The existing mixed envelope Ajv/SQLite test and grouped package test passed (8 and 9 assertions). The new mixed shape test checks first-party validator against Ajv: it was red for a singleton-only version-5 bundle, then passed 20 assertions after requiring a group; it also checks missing witness/evidence, unknown fields, null/malformed creation target, invalid group digest and mixed-shape substitution. No Cargo build, native mixed publisher or live Hub was run.

Tests were run through `repo tools exec --light bun -- test` on the respective `🧩️mixed/📦️staging/🧪️tests/🔗️source-binding.test.ts`, `🧩️mixed/📦️staging/🧪️tests/🟦️.test.ts`, `🧬️schema/🧩️mixed-bundle/🧪️tests/neutral.test.mjs`, `🧬️schema/🧩️mixed-bundle/🧪️tests/🔒️schema.test.ts`, and `🧬️schema/🧩️group-package/🧪️tests/neutral.test.mjs`; the staging test used `SEMIO_TEST_SCRATCH` pointing into this ticket's generated directory.


## Exact staging and schema validation

The held singleton's parsed package rows are now compared, before copying, to the exact committed selection of `pluginId`, `packageId`, and `version`. Empty, missing, duplicate, foreign, or different-version identities fail closed; row order is immaterial. This is a selection check inside the same held-source scope, not a durable cut witness. The production files are exactly:

- `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts`
- `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🧩️mixed/📦️staging/🟦️.ts`
- `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json`

Copyable validation from the repository root (the scratch directory must exist):

```sh
repo tools exec --light bun -- test './🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🧩️mixed/📦️staging/🧪️tests/🎯️singleton-selection.test.ts' './🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🧩️mixed/📦️staging/🧪️tests/🔗️source-binding.test.ts'
SEMIO_TEST_SCRATCH='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated' repo tools exec --light bun -- test './🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🧩️mixed/📦️staging/🧪️tests/🟦️.test.ts'
repo tools exec --light bun -- test './🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🧪️tests/neutral.test.mjs' './🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🧪️tests/🔒️schema.test.ts' './🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-package/🧪️tests/neutral.test.mjs'
```

The first command exited 0 with 2 tests and 24 assertions; its roster law had failed before the production guard existed. The second exited 0 with 1 test and 31 assertions, including differing committed version refused before factory production. The schema tests previously exited 0 with 8, 20, and 9 assertions respectively. The neutral roster vectors compare the extracted production check with an independent SQLite set-and-uniqueness oracle. The staged test exercises the actual staging function with held-scope ports; it does not claim a live authenticated publication.
