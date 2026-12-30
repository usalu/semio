# Conditional five-factory WFC rollout

This is a read-only source audit, not a size result or a rollout. Proceed only if the exact admitted core exceeds its ordinary guard. The live WFC owner still exports one aggregate component and registers all five artifacts, rosters and solve factories. The five registration crates instantiate their declarations against the ten-variant `WfcApps`; a shard depending on them unchanged would still depend on the aggregate fleet.

## Authored identities

Each row has standard `1`, subset `*`, editor and viewer surfaces, and an inference ending in `.solve`. The source-declared artifact kind, document schema and codec identity below have the same `s.wfc` stem. App IDs shown are the direct standard/subset/surface coordinates; verify the emitted descriptor before publishing.

| Kind and schema | Editor | Viewer | Native codec snapshot/mutation |
| --- | --- | --- | --- |
| `s.wfc.bitmap` | `s.wfc.bitmap@1/*#editor` | `s.wfc.bitmap@1/*#viewer` | `BitmapSnapshot`, `BitmapMutation` |
| `s.wfc.grid2d` | `s.wfc.grid2d@1/*#editor` | `s.wfc.grid2d@1/*#viewer` | `Grid2dSnapshot`, `Grid2dMutation` |
| `s.wfc.wfc2d` | `s.wfc.wfc2d@1/*#editor` | `s.wfc.wfc2d@1/*#viewer` | `Wfc2dSnapshot`, `Wfc2dMutation` |
| `s.wfc.grid3d` | `s.wfc.grid3d@1/*#editor` | `s.wfc.grid3d@1/*#viewer` | `Grid3dSnapshot`, `Grid3dMutation` |
| `s.wfc.wfc3d` | `s.wfc.wfc3d@1/*#editor` | `s.wfc.wfc3d@1/*#viewer` | `Wfc3dSnapshot`, `Wfc3dMutation` |

Evidence: each artifact’s `🏅️standards/🔖️1/🦀️.rs` declares its kind, schema and codec capability; its `🪆️subsets/✳️any/🦀️.rs` declares both real surfaces and native IO. Four IO roots construct `store::bare_artifact_codec` from the row’s snapshot and mutation; Grid3d uses `io::native_snapshot_codec()` which does the same. The source probe is run `20261228T175456066Z-78244-obld5g`. Live WFC component metadata confirms the five editor playground IDs, not the emitted viewer descriptor.

## Minimal owner changes if the measured gate requires them

1. Add a language-neutral roster fixture/schema from the five authored pairs, checking unique ten app IDs, original kind/schema and codec identity, shared plugin/package identity, five solve routes, complete capability parity and selected codec owner/creation target. Require emitted descriptor equality and independent library validation before trusting the roster.
2. In `🌎️hub/🧩️compositions/🀄️wfc/🧩️component/📦️packages/🦀️rust/Cargo.toml`, author ordered `factory-shards`, `factory-codec-owner` and a legitimate `factory-creation-target`, retaining the existing owner and playground metadata. The PDF component metadata and its shard runtime/component packages provide the current implemented schema and registration pattern.
3. Under `🌎️hub/🧩️compositions/🀄️wfc/🧩️shards`, add five independent runtime packages and component cdylib packages (one runtime root and Cargo manifest plus one export root and manifest per shard), with explicit component IDs. Each runtime closes its own two existing per-app dispatch crates and supplies its own typed conversion, declaration, rosters, matching solve inference/activation and mounted policy. Refactor the five `🗃️apps/<artifact>/🦀️.rs` registration owners to accept the correct shard app type or place the typed registrations inside the shard; do not retain their current `WfcApps` instantiation or import the aggregate root into the shards. Add package membership/dependency routing in `🌎️hub/Cargo.toml` and the generated dependency catalog only through its normal owner.
4. Establish and test codec ownership before releasing: `🏭️factory-assets/📦️catalog-package/🟦️.ts` probes the **one** `factory-codec-owner` for all merged descriptor kind/schema pairs through `🧭️bootstrap-selection/🟦️.ts`. A shard containing only its local artifact codec cannot furnish five native open targets. A valid solution must expose all five actual bare codecs from the selected app-bearing owner without pulling all ten app factories, and preserve the real original creation path; otherwise the factory ownership contract itself needs a separately designed change. The roster currently permits one creation target; proving all five genesis/open routes is an explicit gate, not inferred from that one target.
5. Verify the merged actual descriptor’s ten IDs, full schemas, rights, inferences and activation coverage; probe the selected owner against all five kinds and compare independently produced codec fingerprints. Then verify all five real editor/viewer creation, switch, close and archive journeys, cancellation/receipts, and browser network activation routing. The bridge dynamically loads the selected component; only observed browser traces establish all requested routes. Measure each resulting core and the actual page transfer with the ordinary guard and do not assume any saving.

No generated descriptor, five-shard implementation, compiler result or codec-creation proof is claimed by this note.

The shared constructor owner `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/🏭️factory/📥️lifted/🏪️store/🦀️.rs` resolves `bare_artifact_codec<P, Mutation>` through `BoundedArtifactCodecOwners`; its assembled codec records the concrete schema, snapshot extension, typed native snapshot identity, SQLite codec, pack-schema hash and concrete reference callbacks. The compile-text and pack replay callbacks parse through `ArtifactPackGenesisProducer`. This verifies the live constructor’s source routing, not that any proposed owner exposes all five or that all genesis paths pass at runtime (run `20261228T175624077Z-85532-oqo6og`).
