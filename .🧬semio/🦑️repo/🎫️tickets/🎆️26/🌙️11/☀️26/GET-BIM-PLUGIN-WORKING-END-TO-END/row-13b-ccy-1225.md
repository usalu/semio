# 🆕️ Row 13b: File > New offers the plugin's templates (`~/.frz/ccy-r13b`, 2026-12-25)

**Written, not built or type-checked.** Separate patch that can be left out; it builds on row 13 (`row-13-ccy-1225.md`).

`H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`, `N` = `H/🆕️new-document`.

## Design

- **Declaration (no manifest schema change):** an app offers templates by declaring the command `newFromTemplate` with a required choice argument `template`. Both ids are in `N/🧫️fixtures/🔣️.json` under `templates`, and its schema requires them. BIM already declares exactly this, with EN/DE option names. An app without it behaves as before.
- **Choice:** `os.newDocument` takes the arguments of that command, so File > New reads "New…" / "Neu…" and opens the existing staged command form (keyboard, labelled controls, EN/DE). Execute stays disabled until a template is chosen. Nothing is preselected.
- **Run:** on Execute, New works as before (new instance, empty document, kept and shown; the replaced one stays in the local documents). Then the app's own command runs on the shown document with the chosen arguments, so `file` opens its picker and Undo returns to the empty document.
- **Current document:** nothing happens before Execute.

## Changed files

- `N/🟦️.ts`: `newDocumentTemplateArgsV1`, `newDocumentTemplateCommandV1`.
- `N/🧫️fixtures/🔣️.json`, `N/🧬️schema/🔣️.json`: `templates`.
- `N/🧫️fixtures/🧩️templates/🔣️.json` (new): laws.
- `N/🧪️tests/🆕️create/🟦️.ts`: law for the fixture, EN/DE, command lookup.
- `…/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx`: `buildOsCommands` has a new last, defaulted parameter.
- `H/🎨️theme-driver-settings/🎨️theme-and-driver-state/🟦️.tsx`: passes the arguments.
- `H/📤️document-transfer-tabs/🔶️scope/🟦️.tsx`, `H/🧩️shell-core-state/🟦️.ts`: `newDocument` answers the shown instance or `null`.
- `H/🔎️command-bar/🔸️command/🟦️.tsx`: runs the template command once the new document is the session.
- BIM `…/✏️editor/🎮️commands/🆕️new-from-template/🦀️.rs`: docstring only.

## Run

- The two pure functions against the law fixture, with `~/.local/bin/node`: passed.
- Ajv: the declaration fixture is valid against its schema.

## Not run or not checked

- No vitest, no `tsc`, no cargo, no browser.
- Not checked live: that the command is accepted right after the session switch (effect ownership), and that the `file` template's picker still opens (browsers require a recent user action, and creating the document takes time).
- The staged choice is remembered like any command argument, so a second Alt+N with the form open executes it.
- The wgpu shell has no File > New, so nothing changed there.
- No third-party library reproduces the selection rule; Ajv validates only the schema.

## Second reading (2026-12-25)

Read only: no `tsc`, vitest or browser. A node check of the two pure functions against the law fixture passed after the edits.

- **Fixed, host layout:** the pending template waited for `session.instanceId`, but a host shows the new document as a spawned tab and the session stays the host. The template never ran and stayed pending. It now compares the command target (`resolveSyncTargetSession`).
- **Fixed, stale pending:** a template that did not match stayed pending and could later run on that document after the user had worked in it. It is now consumed on the first render after New and dropped unless the target is the new program.
- **Fixed, wrong program:** instance ids were compared without the plugin, and the command lookup could return another loaded program's `newFromTemplate`. `newDocument` now answers `{pluginId, instanceId}`; the lookup takes plugin and app.
- **"From a model file":** no change needed. `applyRequestFileOpenEffect` checks `fileChooserAllowedV1()`; with the activation expired it shows `file-chooser-blocked` with a retry button instead of opening a picker that never answers. If ignored, the new document stays empty.
- **Previous document:** nothing runs on it. A failed or cancelled New answers `null`, so no template is dispatched and the old document stays shown.
- **Not checked:** in a host, whether effects of a command sent to a spawned program pass the effect-owner check (`document-load-effects` compares the owner's instance with the target's). This is the same route as any palette command there.
