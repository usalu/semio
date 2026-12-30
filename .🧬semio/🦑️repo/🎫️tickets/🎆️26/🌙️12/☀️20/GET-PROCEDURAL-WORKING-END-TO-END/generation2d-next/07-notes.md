# ⌨️ 07: wire every port by keyboard, type numeric node inputs (patch only)

Patch: `07-keyboard-connect.patch`, `patch -p1` from the repo root. Dry-run on the live tree and a real apply on copies equal the intended files; TS/TSX transpile with esbuild. No unapplied patch in `generation2d-next/` or `generation3d-next/` names any of its files. **Not run**: vitest, typecheck, cargo, browser. The Rust is not compiled.

## Causes found

- A form existed (`Connect ports`), but Preview/Export/Action inputs have the port id `""`, equal to the "Choose" option, so they could not be picked.
- No wire could be removed by keyboard.
- Numeric operator inputs (e.g. rotate `angle`, `cx`, `cy`) had no in-place editor: no extension declares a number control.
- Both procedural editors refused `setNodeParam`, so the existing choice/toggle editors failed there too.
- `removeWidget` / `connectMediaPorts` declared no arguments, so the palette fired them empty.

## Keys and labels (same element in 2D and 3D, any editable flow graph)

| Step | Keys | en | de |
| --- | --- | --- | --- |
| Open the form | Tab to button, Enter/Space | `Connect ports` | `Anschlüsse verbinden` |
| Source node (focused on open) | type-ahead / arrows | `Source node` | `Quellknoten` |
| Source port | Tab, arrows | `Source port` | `Quellausgang` |
| Target node (only inputs that fit, no cycle) | Tab, arrows | `Target node` | `Zielknoten` |
| Target port | Tab, arrows | `Target port` | `Zieleingang` |
| Confirm | Tab, Enter | `Connect` | `Verbinden` |
| Cancel | Escape, or button | `Cancel` | `Abbrechen` |
| Remove a wire (list inside the open form) | Tab, Enter | `Disconnect A · p → B · q` | `A · p → B · q trennen` |

- Unnamed input (Preview, Export, Action) is listed as `input` / `Eingang`.
- Announced (polite live region, `flow-connect-status`), only once the scene shows the change: `Connected …` / `… verbunden`, `Disconnected …` / `… getrennt`; on cancel `Connection cancelled` / `Verbinden abgebrochen`. A refused connect announces nothing here (the host's fault notice does).

`data-testid`s are unchanged: `flow-connect-open|source-node|source-port|target-node|target-port|submit|cancel`. New: `flow-connect-disconnect`, `flow-connect-status`. Option values are unchanged except the unnamed port, whose value is `@`. Behaviour change for journeys: the target lists are filtered (incompatible, already connected and cycle-closing inputs are absent).

## Numeric input

Unwired port of type `number` → button `Edit <PORT>` / `<PORT> bearbeiten` (with `: value` appended once set) → Enter → text field of the same name (focused) → type (`30` or `30,5`) → Enter. Escape closes. Buttons exist only while the port row is drawn (zoom level of detail). `<PORT>` is the channel's translated name or the drawn row text; two nodes with the same port give two equal names, so use `nth`.

The journey vocabulary (`🦑️repo/…/🧪️testing/🧮️matrix`) already has what is needed, nothing added: `{"do":"press",…,"key":"Enter"}`, `{"do":"fill","target":{"role":"textbox","name":…},"text":{"en":"30","de":"30"}}`, then `press Enter` on the textbox.

## Files

- `📺️renderer/…/🕸️NodeGraph/`: `🔌️keyboard-connection/{🟦️.tsx,🧪️tests/*}`, `🟦️.tsx` (4 lines), `♿️outline/🟦️.tsx` (empty port name), `🎛️operator-inputs/{🟦️.ts,🧫️fixtures,🧪️tests}`
- `🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts`, `🖱️ui/🧱️elements/📚️I18n/🟦️.tsx` (5 keys)
- generation2d `✏️editor/🎮️commands/✏️node-graph-edit/{🦀️.rs,🧪️tests}`, `✏️editor/🦀️.rs` (command args)
- generation3d `✏️editor/🎮️commands/✏️node-graph-edit/🦀️.rs`, `🗿️artifacts/🧊️generation3d/🦀️.rs` (command args)

## Tests to run

- vitest: `🔌️keyboard-connection/🧪️tests` (graphlib is the acyclicity oracle), `🎛️operator-inputs/🧪️tests`, `♿️outline/🧪️tests`; typecheck of the renderer and ui.
- Rust: `semio-s-artifact-procedural-2d-node-graph-edit` (new `set_node_param_types_one_operator_input`), `…-3d-node-graph-edit`, both editors' command-surface laws (they may pin declared args).

## Open

- The `Reset` button of an in-place editor sends `null`, which both procedural editors still refuse (with a fault). Reset needs a param-removal leaf.
- 3D has no new Rust law for `setNodeParam`; `replace`/`change-widget-input` mapping is untested until written or journeyed.
- The palette form for the two commands asks for raw ids; the graph form and the Delete key are the usable paths.
- An empty `targetPortId` in the palette form depends on the shell sending an omitted optional text as `""` (the parser defaults it).

## Review 2026-12-23 (patch updated; nothing compiled or run)

- Fixed, typecheck: `🔌️keyboard-connection` test typed `graphHost`'s nodes as `typeof nodes`, which the `sinks` fixture (ports without `valueType`) does not fit; now `NodeGraphScene["nodes"]`.
- Checked against definitions, no change: command args, `setNodeParam` and `connect` row decoding (empty port ids allowed), 2D and 3D leaf builders, `{{name}}` placeholders (the owned i18n engine keeps unknown ones), `graphlib` dependency.
- Still open besides the list above: Escape right after `Disconnect …`, before the scene shows it, announces "cancelled" and drops the pending announcement; in 3D, a number typed on a port the operator's `params` does not record is refused (`mutation.target-missing`).

## Rebase 2026-12-23 (later)

Rebased onto the live `♿️outline` (paging, problem list, per-port peers): only its two empty-port-name lines were redone; all other files applied unchanged. Read against the new base; nothing compiled or run.
