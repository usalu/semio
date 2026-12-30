"""Cmd/Ctrl+F opens document Find and Cmd/Ctrl+P prints while the PDF editor has the keyboard (defects 9 and 17)."""
import json
exec(open(__import__("pathlib").Path(__file__).with_name("stage-ui-edit.py")).read())
P = "✏️editor/🖼️page/"

A = P + "🔭️view/🎬️actions/🦀️.rs"
edit(A, "pub const VIEW_ACTION_IDS: [&str; 52] = [", 'pub const VIEW_ACTION_IDS: [&str; 54] = ["find", "print", ')
edit(A, "pub const VIEW_ACTION_LABELS: [(&str, &str); 52] = [", 'pub const VIEW_ACTION_LABELS: [(&str, &str); 54] = [("Find in Document", "Im Dokument suchen"), ("Print Document", "Dokument drucken"), ')
edit(A, "pub const VIEW_KEYBINDINGS: [(&str, &str); 29] = [", 'pub const VIEW_KEYBINDINGS: [(&str, &str); 31] = [("mod+f", "find"), ("mod+p", "print"), ')
edit(A, "/// ⌨️ The keyboard chords of the view tools; `mod+f` stays the shell's own find surface.", "/// ⌨️ The keyboard chords of the view tools; `mod+f` and `mod+p` take the shell's find and palette chords while the editor has the keyboard.")
edit(A, "const VIEW_ONLY_ACTION_IDS: [&str; 26] = [", 'const VIEW_ONLY_ACTION_IDS: [&str; 27] = ["find", ')
edit(A, '        "zoom-in" => ViewIntent::ZoomIn,\n', '        "find" => ViewIntent::Find,\n        "print" => ViewIntent::Print,\n        "zoom-in" => ViewIntent::ZoomIn,\n')

V = P + "🔭️view/🦀️.rs"
edit(V, "    EditText,\n    CloseTextEdit,", "    EditText,\n    CloseTextEdit,\n    Find,\n    Print,")
edit(V, "ViewIntent::EditText | ViewIntent::Nudge(..)", "ViewIntent::EditText | ViewIntent::Find | ViewIntent::Print | ViewIntent::Nudge(..)")

W = "✏️editor/🫫️transient/🧵️work/🦀️.rs".replace("🫫️", "🫧️")
edit(W, "            let mut effects = Vec::new();\n            if action == \"commit-text-edit\" {", '''            if intent == ViewIntent::Find {
                return forwarded(Vec::new());
            }
            if intent == ViewIntent::Print {
                return forwarded(vec![window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "print-document", semio_framework_value::DslValue::from(serde_json::json!({})))]);
            }
            let mut effects = Vec::new();
            if action == "commit-text-edit" {''')

E = "✏️editor/🦀️.rs"
edit(E, '["zoom-in", "zoom-out", "fit-page"', '["find", "print", "zoom-in", "zoom-out", "fit-page"', 1)
edit(E, '"canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "zoom-in",', '"canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "find", "print", "zoom-in",')
K = "✏️editor/🧰️kit/🧾️pdf17/🦀️.rs"
edit(K, 'snapshot_editing_command_roster!($command, ["zoom-in",', 'snapshot_editing_command_roster!($command, ["find", "print", "zoom-in",')

H = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
S = H + "🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts"
edit(S, '''export function reservedShellChordsV1(shellTable: Readonly<Record<string, string>>, overrides: Readonly<Record<string, string>> = {}): ReadonlySet<string> {''', '''export function reservedShellChordsV1(shellTable: Readonly<Record<string, string>>, overrides: Readonly<Record<string, string>> = {}, claimed: ReadonlyMap<string, string> = new Map()): ReadonlySet<string> {''')
edit(S, '''      if (chordCarriesAcceleratorV1(chord)) reserved.add(chord);''', '''      if (chordCarriesAcceleratorV1(chord) && !claimed.has(chord)) reserved.add(chord);''')
edit(S, '''//#region 🗣️UnownedHint''', '''//#region 🤝️ClaimedShellChords
/** 🤝️ The shell verbs an app may take over by binding their chord: a document editor's own find and print replace the shell's find surface and command palette while it has the keyboard. */
export const APP_CLAIMABLE_SHELL_CONTROLS_V1 = ["ui.find.toggle", "ui.search.toggle"] as const;

/** 🤝️ Every claimable shell chord an app keybinding takes over, mapped to the shell verb it takes it from; an override of the verb or of the action moves the chord. */
export function appClaimedShellChordsV1(
  keybindings: readonly { readonly keys: string; readonly action: { readonly action: string } }[],
  shellTable: Readonly<Record<string, string>>,
  overrides: Readonly<Record<string, string>> = {},
): ReadonlyMap<string, string> {
  const bound = new Set(keybindings.flatMap((binding) => effectiveChordsV1(binding.keys, binding.action.action, overrides)));
  const claimed = new Map<string, string>();
  for (const controlId of APP_CLAIMABLE_SHELL_CONTROLS_V1) {
    for (const chord of effectiveChordsV1(shellTable[controlId] ?? "", controlId, overrides)) if (bound.has(chord)) claimed.set(chord, controlId);
  }
  return claimed;
}

/** 🔎️ Gives the keyboard to the field a claimed find verb belongs to, the one keyed `…-<actionId>`, once it is rendered; gives up after `frames` frames. */
export function focusClaimedFieldV1(root: ParentNode | null, actionId: string, schedule: (next: () => void) => void, frames = 60): void {
  const field = root?.querySelector<HTMLInputElement>(`input[data-ui-node-key$="-${actionId}"], [data-ui-node-key$="-${actionId}"] input`);
  if (field) {
    field.focus();
    field.select();
  } else if (frames > 0) schedule(() => focusClaimedFieldV1(root, actionId, schedule, frames - 1));
}
//#endregion 🤝️ClaimedShellChords

//#region 🗣️UnownedHint''')

D = H + "🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx"
edit(D, "effectiveChordsV1, hoveredWindowIdV1,", "appClaimedShellChordsV1, effectiveChordsV1, focusClaimedFieldV1, hoveredWindowIdV1,")
edit(D, '''      if (event.defaultPrevented || controlOwnsKeyboardEvent(event)) return;
      if (!session) return;
      const keyApp = focusedApp ?? session.app;''', '''      if (event.defaultPrevented || !session) return;
      const keyApp = focusedApp ?? session.app;
      const claimedChords = appClaimedShellChordsV1(keyApp.keybindings, SHELL_KEYBINDINGS, uiKeybindingOverrides);
      const claimedChord = [...claimedChords.keys()].find((chord) => keyboardEventMatchesChord(event, chord));
      if (claimedChord === undefined && controlOwnsKeyboardEvent(event)) return;''')
edit(D, "reservedShellChordsV1(SHELL_KEYBINDINGS, uiKeybindingOverrides);", "reservedShellChordsV1(SHELL_KEYBINDINGS, uiKeybindingOverrides, claimedChords);")
edit(D, "editableFocused: controlOwnsKeyboardEvent(event), isCommand", "editableFocused: claimedChord === undefined && controlOwnsKeyboardEvent(event), isCommand")
edit(D, '''          if (binding.action.action === "canvasEscape") void dispatchKey(); else void chainKeyDispatch(dispatchKey, event.repeat ? `${binding.action.action}|${targetWindowId}` : undefined);''', '''          if (binding.action.action === "canvasEscape") void dispatchKey(); else void chainKeyDispatch(dispatchKey, event.repeat ? `${binding.action.action}|${targetWindowId}` : undefined);
          if (claimedChords.get(chord) === "ui.find.toggle") focusClaimedFieldV1(scope.rootRef.current, binding.action.action, (next) => void requestAnimationFrame(next));''')

N = H + "🧱️elements/🏛️ShellHost/📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts"
edit(N, '''  useActionHotkey(
    "ui.search.toggle",''', '''  const claimedByApp = [...appClaimedShellChordsV1(session?.app.keybindings ?? [], SHELL_KEYBINDINGS, uiKeybindingOverrides).values()];
  const paletteClaimed = claimedByApp.includes("ui.search.toggle");
  const findClaimed = claimedByApp.includes("ui.find.toggle");
  useActionHotkey(
    "ui.search.toggle",''')
edit(N, '''    useCallback(() => dispatch({ type: "SET_SEARCH_OPEN", value: (open) => !open }), []),
    undefined,
    [],''', '''    useCallback(() => dispatch({ type: "SET_SEARCH_OPEN", value: (open) => !open }), []),
    { enabled: !paletteClaimed },
    [paletteClaimed],''')
edit(N, '''    useCallback(() => dispatch({ type: "SET_FIND_OPEN", value: (open) => !open }), []),
    undefined,
    [],''', '''    useCallback(() => dispatch({ type: "SET_FIND_OPEN", value: (open) => !open }), []),
    { enabled: !findClaimed },
    [findClaimed],''')
edit(N, 'import { useActionHotkey } from "@semio-tech/ui-react";\n', 'import { useActionHotkey } from "@semio-tech/ui-react";\nimport { SHELL_KEYBINDINGS } from "@semio-tech/ui/modules/control-keybinding-context";\nimport { appClaimedShellChordsV1 } from "../../⌨️window-scope/🟦️.ts";\n')

F = H + "🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️window-scope/🔣️.json"
edit(F, '  "reservedChords": {\n', '''  "claimedChords": {
    "note": "🤝️ An app binding the chord of the shell's find surface or command palette takes it over; any other shell chord stays the shell's.",
    "shellTable": { "ui.find.toggle": "mod+f", "ui.search.toggle": "mod+p", "ui.window.focus": "mod+shift+enter" },
    "cases": [
      { "id": "an app with its own find and print", "keys": ["mod+f", "mod+p", "mod+shift+enter"], "overrides": {}, "claimed": [["mod+f", "ui.find.toggle"], ["mod+p", "ui.search.toggle"]], "reserved": ["mod+shift+enter"] },
      { "id": "an app without them", "keys": ["mod+g"], "overrides": {}, "claimed": [], "reserved": ["mod+f", "mod+p", "mod+shift+enter"] },
      { "id": "a user who moved the palette", "keys": ["mod+p"], "overrides": { "ui.search.toggle": "mod+alt+s" }, "claimed": [], "reserved": ["mod+alt+s", "mod+f", "mod+shift+enter"] }
    ]
  },
  "reservedChords": {
''')
C = H + "🧪️tests/⌨️window-scope/🟦️.ts"
edit(C, "  readonly reservedChords: {\n", '''  readonly claimedChords: {
    readonly shellTable: Readonly<Record<string, string>>;
    readonly cases: readonly { readonly id: string; readonly keys: readonly string[]; readonly overrides: Readonly<Record<string, string>>; readonly claimed: readonly (readonly [string, string])[]; readonly reserved: readonly string[] }[];
  };
  readonly reservedChords: {
''')
edit(C, '''  const reserved = reservedShellChordsV1(fixture.reservedChords.shellTable, fixture.reservedChords.overrides);
''', '''  for (const row of fixture.claimedChords.cases) {
    const claimed = appClaimedShellChordsV1(row.keys.map((keys) => ({ keys, action: { action: `app.${keys}` } })), fixture.claimedChords.shellTable, row.overrides);
    assert.deepEqual([...claimed].sort(), [...row.claimed].sort(), `${row.id}: claimed`);
    assert.deepEqual([...reservedShellChordsV1(fixture.claimedChords.shellTable, row.overrides, claimed)].sort(), [...row.reserved].sort(), `${row.id}: reserved`);
  }

  const reserved = reservedShellChordsV1(fixture.reservedChords.shellTable, fixture.reservedChords.overrides);
''')
edit(C, "reservedShellChordsV1,", "appClaimedShellChordsV1, reservedShellChordsV1,")

M = P + "🧱️model/🦀️.rs"
edit(M, 'const PAGE_ACTIONS: &[&str] = &[\n', 'const PAGE_ACTIONS: &[&str] = &[\n    "find",\n    "print",\n')
