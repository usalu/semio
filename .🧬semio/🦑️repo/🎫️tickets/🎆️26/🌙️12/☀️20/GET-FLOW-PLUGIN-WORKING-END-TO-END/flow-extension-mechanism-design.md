# Flow: open extension mechanism (binding design, 22 Dec 2026)

Goal: a tenth extension needs one new folder and no edit anywhere else. Everything Flow shows or evaluates for it comes from its manifest.

## 1. One source of identity
- The folder's `[package.metadata.semio]` and the manifest are the only places that name an extension. Manifest id = deployment name = activation key. `primitive` stops calling itself `core`: id `primitive`, `on-node-kind:primitive`.
- Target apps: an extension contributes to the topic `flow.extension`, not to named apps. Every app that consumes the topic receives it. The constants `flow-play` / `procedural3d-play` leave all bundles.
- Root `Cargo.toml`: the nine `exclude` rows become one row for the folder `✏️s/🔌️plugins/🌊️flow/🧩️extensions` (Cargo excludes by path prefix; prove it with `cargo metadata` for the root and for one extension).

## 2. What a manifest may contribute
| Member | Meaning |
|---|---|
| `operators`, `schemas` | as today |
| `conversions` | `{from, to, operator}`: Flow inserts the operator's evaluation when a wire joins two value types that do not match. One direct step only, never a chain |
| `controls` | per input channel: `slider, number, toggle, text, choice, color, date, button, file` with its range/choices. Flow draws it at the port or as an input node |
| `displays` | per output channel or value type: `text, number, table, chart, image, color, geometry, tree`. Flow draws it in the output node |
| `templates` | named clusters (graph as data) shown in the palette and inserted as a cluster |
| `translations` | `en` and `de` for names, summaries, channels, groups, choices, template names; `🌐️translations/🔣️.json` in the extension's folder |

The closed `Widget` list stays the document's set of node *shapes*. Extensions extend through controls, displays and templates, so documents remain readable without the extension. The unused manifest members `widgets`, `commands`, `settings` and the three dead installer functions are removed.

## 3. Failures stay with their extension
- Each manifest is decoded and registered on its own. A bad one is left out with a typed diagnostic (extension, member, reason, en/de); all others load.
- Same operator, schema, conversion or template id in two extensions: neither silently wins. The extension that sorts first by id keeps it, the other gets a diagnostic naming both. Two extensions with one id: same rule by plugin id.
- Diagnostics are visible in the palette (a row in the extension's section) and in the accessibility tree.
- A node whose operator is missing keeps its label, parameters, ports and wires, shows "extension missing / Erweiterung fehlt" with the extension's id, and works again when the extension returns. For this the document stores the extension id and version with the node (new members, no compatibility reading of older documents).
- An output or input that no longer exists keeps its wire as unresolved, drawn as such. Never dropped silently, never rewired by position.

## 4. Values stay current
Load, update and removal each raise the registry generation once. Only nodes of the changed extension, and what depends on them, are evaluated again.

## 5. Making one
- `repo` operation `flow extension create <name> --en <title> --de <title>`: writes the folder from one template (crate, component, package script, one example operator, translations, language-neutral cases, the test that checks them). It refuses an existing name. It uses the authoring functions (`FL/🗃️operators/✍️authoring`), so an operator is one declaration plus one function.
- `F/🧩️extensions/📖️README.md`: how to create, declare, translate, test, preview; every member of section 2 with a short example; en and de.

## 6. Proof
- Language-neutral cases for section 2 and 3 with the Rust result and a second implementation in TypeScript against the same file.
- Conflict, bad manifest, missing, returning, updated extension each have a case.
- A tenth extension, made in its own session with the operation above only, touches no file outside its folder (generated catalogues excepted).
