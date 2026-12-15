# 🔎 Audit: `schema s.stdio.json has multiple installed owners`

Read-only audit. No source file was edited and no git command was run.

## Verdict

This is a bug in owner collection, not a real duplicate declaration. One plugin, `stdio-text`, declares two editor apps for the same artifact kind (the `*` subset and the `i-json` subset). The collector keys owners by `(plugin_id, app_id)` instead of by plugin, so the two sibling apps count as two owners. The collector also reuses the artifact kind (`s.stdio.json`) as if it were a schema identity. No second plugin declares a `s.stdio.json` editor in any descriptor.

## Where the message comes from

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs:195-198` `declared_artifact_owner`. Builds `owners` as a `BTreeSet<(plugin_id, app_id)>` over every kind whose `schema` matches. If `owners.len() > 1` it returns `PreconditionFailed` with the message.
- Owner collection: same file, `installed_kinds_from_descriptors` at lines 164-188.
  - Line 172: `owned` = the app's `artifact_kinds` whose `id == dialect.artifact_kind`.
  - Lines 174-177: the schema chain is `dialect.artifact_kind` (the kind, e.g. `s.stdio.json`), then `io.artifact_schema` (e.g. `stdio.json`), then each owned kind's `schema`.
  - Line 179: the map key is `(schema, plugin_id, app_id)`, so two apps of one plugin produce two entries.
- Callers of the failing check:
  - `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🗿️artifact/🦀️.rs:217` (`artifact_create` kind check, the path the user hit).
  - Same file, line 475 (binding of persisted artifacts).
  - `🧩️artifact-creation-and-routing/🦀️.rs:35` and `:79` (creation, canonical owner from SPR).
  - `🔌️plugin-activation-and-bindings/🦀️.rs:214` (`bind_folder_session_document`, reopen of folder artifacts).
- Descriptors are the only input. `installed_artifact_kinds` (line 151-161) reads the registry's `🔣️.json` package descriptors (Folder) or the hub-selected descriptors (Hub). Native catalog `openTargets` are not read here.

## Which declarations claim `s.stdio.json`

Scanning all 140 committed `🔣️.json` package descriptors with the same collection rule:

| Declaration | Editor apps | Notes |
|---|---|---|
| `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json:22762` | `s.stdio.json@rfc8259/*#editor` | plugin `stdio-text` |
| same file `:28267` | `s.stdio.json@rfc8259/i-json#editor` | plugin `stdio-text`, sibling subset |

Both apps have `dialect.artifactKind = s.stdio.json` and `io.artifactSchema = stdio.json`. Result: the owner set for `s.stdio.json` and for `stdio.json` has two entries, both from `stdio-text`, so the check fails.

Other declarations checked:

- `🗄️stdio/🧩️component/🔣️.json` (plugin `stdio`): editors only for `s.stdio.md`. It does not declare json.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🧩️composition/🔣️.json`: composition contribution, `owner: stdio-text` for both editors, plus `openTargets` (`factoryId stdio.native.json.v1`, `surfaceId stdio.json.editor`). This is a composition contribution, not a package descriptor, and it agrees with `stdio-text` as owner.
- `🌎️hub/🧩️compositions/🗄️stdio/📇️publication/📜️native-catalog.json:296` and `.🧬semio/🌐os/trusted-stdio-catalog/trusted-stdio-catalog.json` (~line 290): native codec `openTargets` for `s.stdio.json` (`surfaceId stdio.json.editor`) attributed to `stdio`. This is a native open target, not an app of a descriptor, and `installed_kinds_from_descriptors` never reads it. It is therefore not the cause, but it is a second, inconsistent declaration of json ownership that should be reconciled.
- `🪪️artifact-declaration` files exist only for `gis/gismap`, `stdio/pdf` and `stdio/idml`. None declares `s.stdio.json`.
- `🔮️oracles` are verification evidence, not owner sources.

Real cross-plugin duplicates would show up as two plugin ids. The simulation found none for any schema; every collision is intra-plugin.

## Scope: the same bug hits other stdio plugins

The same intra-plugin collision affects every plugin with more than one editor subset of one kind. Examples from the simulation:

- `stdio.json` / `s.stdio.json` (`stdio-text`, 2 editors).
- `s.stdio.dwg` (`stdio-cad`, `ac1018/*` at `🛠️cad/🧩️component/🔣️.json:43132` and `ac1024/*` at `:48521`).
- `s.stdio.xml`, `s.stdio.docx`, `s.stdio.pptx`, `s.stdio.xlsx`, `s.stdio.zip`, `s.stdio.gif`, `s.stdio.jpg`, `s.stdio.svg`, `s.stdio.tiff`, `s.stdio.pdf`, `s.stdio.step`, `s.stdio.ifc`, `s.stdio.semio`.

`s.stdio.txt` (`stdio-text`, `:17274`) and `s.stdio.dxf` (`stdio-cad`, `:37743`) each have one editor and are not affected.

## GIS dependencies

GIS (`🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json`) composer reads, at `composerEntries` line 38934 onward:

| Read | Line | Affected by the owner bug? |
|---|---|---|
| `s.stdio.dwg` ac1018 | 38948 | Yes, if owner lookup runs on `s.stdio.dwg` (two editors in `stdio-cad`). |
| `s.stdio.dxf` r12 | 38953 | No, single editor. |
| `s.stdio.json` rfc8259 | 38958 | Yes, if owner lookup runs on `s.stdio.json` (two editors in `stdio-text`). |
| `s.stdio.json` rfc8259 geojson | 38963 | Same as above. |
| `s.stdio.txt` utf-8 | 38968 | No, single editor. |

The compose reads are dialect-based, and the owner lookup has no caller in compose code (see callers above), so compose itself is not blocked by this check. Any GIS flow that creates, reopens, binds or exports a `stdio.json` or `stdio.dwg` artifact goes through the failing check. The GIS `dependencies` field (top-level `manifest.dependencies`) lists only `{pluginId: stdio, version: =0.1.0}`, but the reads are served by `stdio-text` and `stdio-cad`. That is a separate manifest inconsistency and should be checked when the GIS plugin is wired.

The gis unit assertions at `🦀️.rs:272-273` cover only `gis.map` and `gis.terrain`, so no test catches this class.

## Recommended clean fix

1. Owner identity is the plugin. In `declared_artifact_owner` (`🦀️.rs:195-198`), collect `BTreeSet<&plugin_id>` instead of `(plugin_id, app_id)`. Error only when two distinct plugins own the schema, which is the real duplicate case.
2. Within the single owning plugin, pick the app deterministically. Prefer the app whose `dialect.subset == "*"` (its id ends in `/*#editor`). If no default exists, return a typed error naming the candidate apps. Do not pick arbitrarily.
3. Separate the two namespaces instead of chaining them. In `installed_kinds_from_descriptors` (`🦀️.rs:172-179`), keep `artifact_kind` (`s.stdio.json`, for creation) and `artifact_schema` (`stdio.json`, for persisted SPR lookup) as distinct fields. Drop the owned-kind chain from the same key. Lookup by kind and by schema then cannot collide across unrelated concepts.
4. Reconcile the json open target. Remove the `stdio` plugin attribution of `s.stdio.json` in `native-catalog.json:296` and `trusted-stdio-catalog`, or make it explicit that it is a native codec open target with no app, so it cannot read as a second owner.
5. Declare the GIS plugin's stdio dependencies for every plugin it reads (`stdio-text`, `stdio-cad`), not only `stdio`.
6. Tests, language-agnostic per CLAUDE.md: a fixture descriptor with one plugin and two sibling subset editors must resolve `s.stdio.json` and `stdio.json` to that plugin and the `*` app; a fixture with two different plugins claiming one schema must still fail with `PreconditionFailed`. Add the stdio-text descriptor case to the existing tests near `🦀️.rs:268-273`. No migration is needed (greenfield).

## Files referenced

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs` (lines 164-188, 195-198, 210-214, 268-273)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🗿️artifact/🦀️.rs` (lines 213-217, 460-475)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧭️plugin-paths-and-descriptor/🦀️.rs` (lines 54-61, 258-263)
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json` (lines 22762, 28267)
- `🌎️hub/🧩️compositions/🗄️stdio/📇️publication/📜️native-catalog.json` (line 296)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🧩️composition/🔣️.json`
- `🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json` (composer reads at lines 38948-38992; manifest dependencies)
