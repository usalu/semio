# IFC insert and georeference export

**Code complete; WASM check passes (`nchk.sh ifc1`: exit 0, 0 errors). Native tests run: 0.**

## Reach
"Insert IFC into Model…" / "IFC in Modell einfügen…" (`insertIfcModel`): command palette and the `transfer` group next to Import Model. No shortcut.

## Behaviour
One paged file read, one undo step, only creates; a bilingual notice counts what came in and what was skipped. Elements already held are kept; equal types and materials are reused; storeys are shared by elevation, else the building is added beside yours.

## Georeference
Export already wrote it (IFC4/4x3 `IfcMapConversion`/`IfcProjectedCRS`, 2x3 `ePSet_*`) and true north. Only a round-trip test for all three schemas was added.

## Files
Under `~/.sbct/next/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/`:
- `🚪️io/📥️import/🏗️ifc/🔀️merge/`: new `➕️insert`; stepped `Comparing` in `📇️exchange`; `🧾️projection`, `🦀️.rs`, `Cargo.toml`, tests
- `🚪️io/📥️import/🏗️ifc/🧪️tests`: georeference test
- `🧬️schema/💡️inferences/📚️type-loading`: `Loader::target_of`
- `✏️editor/`: new `🎮️commands/🧩️insert-ifc` and test; `🆕️new-from-template/📦️packages` (lib, Cargo); `🦀️.rs`, play-app, args bridge, manifest, fault notices, two terminology files, refresh-scope fixture

## Unverified
- No test executed. Their bodies compiled once in an adapted scratch crate (one error, fixed, not recompiled); the real test targets never compiled.
- Undo, repeat insert, storey merging and the UI have never run.
- Decoding and each comparison phase block one turn; large files untimed.

## Environment
`ntest.sh` cannot resolve offline (crates such as `acadrust`, `gltf` were missing). Before the stop instruction I ran private scripts in the `nexttest` lane, which is partly why it is 18 GB. No run of mine is active; the scripts are deleted.
