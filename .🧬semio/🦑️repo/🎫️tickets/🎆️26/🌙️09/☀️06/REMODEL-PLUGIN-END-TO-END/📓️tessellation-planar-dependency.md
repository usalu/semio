# Tessellation planar-preview dependency

Native 471 E0432 reports the unconditional planar-preview import in tessellation. The live tessellation manifest and frozen 475 both omitted the direct dependency; the owner package and framework workspace member/dependency already exist. Added the workspace dependency to the canonical tessellation manifest. Release 462 admitted tessellation in its Wasm closure; 475 requires a new snapshot to contain this fix.

Narrowly updated framework, Remodel artifact, hub, and Fixture Sweep Cargo.lock files: the tessellation edge and, where absent, the local planar package row from an existing production bridge lock. No registry package rows were altered. Bun TOML parsing verified the edge, a unique owner row, and all eight runtime owner dependencies and package rows in each lock, against the owner manifest. This is not Cargo locked resolution or a compile; no heavy build was run.

## 476 missing module

Both live and frozen 476 declare composite_solid at 🧩️composite-solid/🦀️.rs, absent in each; sibling composite_producer and bridges files exist, as does the composite test fixture. No implementation was found in the checkout, ticket inputs or available snapshots. The existing test expects funded multi-face assembly with stable source identity, a valid deduplicated component reference table and paid retirement. No source was changed: a fake empty module or unbounded merger would lose the authored API contract. Fleet blocker g1-m01-278 tracks the missing implementation.

## Recovered composite module

The coordinator restored the authored composite-solid file from peers; its 9,109 bytes hash to 0506fdd25494113ac965f4cb91a3930dd5a16849aabfc7891bd03d1f7d9a167f. Read-only inspection finds revision checks, a zero-item grant guard through retained_clone_grant_admits, a one-face producer/walk and deferred retained ownership, matching the shape of the existing cylinder law. Tests remain unexecuted.

The restored module imports PreviewChannelFlatten and PreviewPartStage from semio_framework_mesh_engine. A repository-wide source search, including ignored files in mesh-engine, found neither type or re-export outside this module; these are a likely next E0432 until their authored owner and exports are restored. No compile was run.

## Mesh owner recovery

Restored the missing mesh model preview-staging and preview-flatten modules, component-references preview-remap module, their two module tests and three referenced model fixtures. Each recovered file matched g1-m14 and g1-server SHA-256; only absent paths were created. Added the peer module declarations and re-exports to the three existing parent files without replacing them. Their peer-only line comparison shows no remaining unmatched source lines.

The component-reference test also includes preview-remap.json, which both peers report missing, so test compilation remains blocked by that fixture. Production imports and explicit module paths are now present by source inspection; no Cargo compile or execution was run.

## Preview remap fixture

The requested preview-remap.json was absent on g1-m14, g1-server, g1-m10 and g1-m17. Authored a three-part fixture with consecutive shared rim and vertex labels and explicit first-seen face, edge and vertex order. An independent Ajv schema check, Lodash uniq output comparison and the existing prior-edge assertions all passed. This validates the fixture law only; the Rust test has not been run.
