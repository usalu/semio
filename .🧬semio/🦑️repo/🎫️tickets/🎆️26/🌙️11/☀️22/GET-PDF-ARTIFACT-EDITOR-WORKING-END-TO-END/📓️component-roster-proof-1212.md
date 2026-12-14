# Independent Component Deployment Roster

The prepared OS plugin component selection proves independently selected plugin deployments exactly partition the full component plan. Each roster identifies a plugin, full-plan pass index, nonempty ordered package names and manifests, and an optional explicitly supplied primary package. It rejects duplicate names or manifests, overlaps, missing or extra packages, changed pass context or member records, jobs or stage dependencies, and deployments spanning passes. Singleton order remains unchanged. This proof does not activate descriptor metadata or change completion, browser, or scheduler behavior.

The language-neutral fixture covers singleton, grouped and interleaved selections, membership mismatch, overlap, duplicate members and invalid primary. SQLite independently checks membership partition and primary membership; AJV checks each resulting roster against the schema. Additional tests cover pass context, split passes and jobs.

Before implementation, focused run 20261212T092203989Z-9433-uhk7ha failed because the roster proof was absent. After implementation, focused run 20261212T092258524Z-10617-azb5hy passed 6 tests and 102 assertions across the new roster fixture and existing prepared plan tests. No build was started.

Production file: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts. Schema and fixtures are under its sibling 📋️roster directory.

## Held factory selection

The captured source plan reads optional factory-shards from the physical catalog manifest. When present it requires the discovered logical component group to consist of exactly that catalog root and the named package and manifest pairs, excludes the catalog root from compilation, and includes all and only the shard members. Without a declaration the single existing component remains the selection. The prepared-cut reader verifies each physical shard manifest and exact held declaration, checks cut custody before and after the asynchronous verification, and rechecks the catalog declaration before returning its immutable roster. All returned manifest paths are repository-relative.

Run 20261212T092646341Z-15654-ngo05e was the expected red test for the missing roster selection. Run 20261212T092949025Z-20147-d90gu6 passed 9 tests and 125 assertions, including SQLite roster membership, AJV roster schema, independent TOML parsing, retained versus live roots, missing shard, invalid prepared member and fabricated proof. The held admission test uses an extracted function with custody and verification seams; it is not a full live held-batch integration test. The actual run was not changed. The independent-selection proof requires each plugin deployment to occupy one workspace/profile pass and rejects a split deployment.

Additional files: 📸️plan/✅️held/🟦️.ts, 📸️plan/🧪️tests/🟦️.ts, 📸️plan/📋️roster/🧪️tests/🔣️factory.json, and 📸️plan/📋️roster/🧪️tests/🟦️factory.test.ts. The existing 📸️plan/🟦️.ts is also updated.

## Prototype-only factory inventory

Factory declarations no longer require component-kind metadata on shard manifests. The snapshot planner expands only prototype selections from the physical roster into a local inventory; each added Cargo manifest must have the declared package, the same semio WIT package identity, a cdylib target and the same Cargo workspace as the catalog root. Extra discovered members with the same plugin identity are rejected. Release plans use the ordinary discovered inventory and retain the root. No live manifest was edited.

Run 20261212T094114781Z-33004-067buk failed before the change because untagged declared members were absent from discovery. Run 20261212T094354145Z-36034-fahf3d passed 9 tests and 131 assertions, including a neutral fixture with independent TOML and SQLite checks of prototype and release selection and rejection of changed WIT identity, missing cdylib, foreign workspace and undeclared discovered member. Changes: 📸️plan/🟦️.ts, 📸️plan/🧪️tests/🟦️.ts and 📸️plan/🧪️tests/🔣️.json. No build was started.
