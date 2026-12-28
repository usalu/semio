# CAD extension lock drift audit (2026-12-28)

Read-only TOML audit of each standalone CAD extension workspace. No lockfile was edited and no compilation was run.

## Confirmed missing edges

All four standalone locks contain the path package `semio-plugin-retained-command`, but each lock package record omits the current required normal dependency `semio-framework-io-base64`. The current declaration is at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/📦️packages/🦀️rust/Cargo.toml:28`. The target package entry itself is present in all four locks; it is the edge that is absent. This manifest timestamp is about 31,710 seconds newer than the four extension locks.

Building has an additional missing edge. Its lock contains `semio-s-artifact-cad-cad-mutations`, but that record omits `semio-framework-artifact-reference`. The current dependency declaration is at `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml:32`. It is inherited from the CAD artifact workspace `workspace.dependencies.semio-framework-artifact-reference`, whose path points to `🧰️framework/🔨️modules/🗿️artifact-reference/📦️packages/🦀️rust`. The mutation manifest is about 29,598 seconds newer than the extension lock. The Structure, Energy, and Shape locks do not contain the cad-mutations package, so this second edge is specific to Building.

The missing path package entries are already present in the relevant locks for both edges. Refreshing the standalone locks should therefore add dependency edges, not introduce those packages. These two source-backed differences explain Building's reported `--locked` drift and the shared Structure/Energy/Shape drift.

## Scope and method

Parsed the Building, Structure, Energy, and Shape `Cargo.toml` and `Cargo.lock` files with Python `tomllib`. Compared each present lock package's dependency list against current normal path dependencies throughout the path-dependency closure; dev-only and optional-only dependencies were not counted as required edges. The independently queued official offline lock reconcile has not been used as evidence in this note.

## Repair and shared lock coverage

The immediately affected CAD and Hub locks were repaired in `20261228T084319357Z-95854-zd2rg5`, with both expected edges independently queried in SQLite in `20261228T084405077Z-98010-tfssfn`.

The same unconditional Retained Command dependency was missing from another 171 live, tracked Cargo workspaces, including the CAD bridge, CAD artifact and development tool, the parent application workspace, and several other plugin bridges. The batch `20261228T084637380Z-4781-l3c2jp` inserted only that entry and the CAD bridge's separate Artifact Reference entry. Both target packages were already present. The repair checked parsed package records before writing, and the independent byte reversal check `20261228T084659422Z-5668-1di6k1` removed exactly the inserted lines and reproduced every original SHA-256. No tracked live Cargo lock with the Retained Command path package still omitted the Base64 dependency at that check. Seven older ticket probe locks remain historical inputs. The locked compiler verdicts are still pending.

