# Fixes for `Z/integration-3` (found while building integration-4), 2026-12-22

All are applied in `Z/integration-4`; none was compiled. `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`,
`E` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor`, `S` = `R/🧱️elements/🏛️ShellHost`.
Files under `R` are live files that integration-3 does not stage: check them out into the stage first. Apply in order; every old text occurs exactly once.

## 1. Ctrl/Cmd+F opens the shell's find instead of the workbook's

### `S/⌨️window-scope/🟦️.ts`

Old:
```ts
export function reservedShellChordsV1(shellTable: Readonly<Record<string, string>>, overrides: Readonly<Record<string, string>> = {}): ReadonlySet<string> {
  const reserved = new Set<string>();
  for (const controlId of Object.keys(shellTable)) {
    const keys
```
New:
```ts
export function reservedShellChordsV1(shellTable: Readonly<Record<string, string>>, overrides: Readonly<Record<string, string>> = {}, yielding: readonly string[] = []): ReadonlySet<string> {
  const reserved = new Set<string>();
  for (const controlId of Object.keys(shellTable)) {
    if (yielding.includes(controlId)) continue;
    const keys
```
Old:
```ts
//#region 🗣️UnownedHint
```
New:
```ts
/** 🤝️ Shell controls an app may take over: where a window of the app owns the chord the app answers it, everywhere else the
 * shell does. The shell's listener yields to a key the app loop has consumed. */
export const YIELDING_SHELL_CONTROL_IDS: readonly string[] = ["ui.find.toggle"];

/** 🤝️ The chords of the yielding controls, after the user's overrides. */
export function yieldingShellChordsV1(shellTable: Readonly<Record<string, string>>, overrides: Readonly<Record<string, string>> = {}): ReadonlySet<string> {
  return reservedShellChordsV1(Object.fromEntries(Object.entries(shellTable).filter(([controlId]) => YIELDING_SHELL_CONTROL_IDS.includes(controlId))), overrides);
}

//#region 🗣️UnownedHint
```

### `S/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`

Old:
```ts
reservedShellChordsV1, routeAppKeybindingV1
```
New:
```ts
reservedShellChordsV1, yieldingShellChordsV1, YIELDING_SHELL_CONTROL_IDS, routeAppKeybindingV1
```
Old:
```ts
      const reservedChords = reservedShellChordsV1(SHELL_KEYBINDINGS, uiKeybindingOverrides);
```
New:
```ts
      const reservedChords = reservedShellChordsV1(SHELL_KEYBINDINGS, uiKeybindingOverrides, YIELDING_SHELL_CONTROL_IDS);
      const yieldingChords = yieldingShellChordsV1(SHELL_KEYBINDINGS, uiKeybindingOverrides);
```
Old:
```ts
          const target = route.target;
```
New:
```ts
          const target = route.target;
          if (target.windowId === null && yieldingChords.has(chord)) return;
```

### `S/📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts`

The second change also stops Ctrl/Cmd+Up in the grid from leaving the page (`ui.nav.up` ran after the grid had used the key).

Old:
```ts
    "ui.find.toggle",
    useCallback(() => dispatch({ type: "SET_FIND_OPEN", value: (open) => !open }), []),
    undefined,
```
New:
```ts
    "ui.find.toggle",
    useCallback(() => dispatch({ type: "SET_FIND_OPEN", value: (open) => !open }), []),
    { preventDefault: true, yieldWhenConsumed: true },
```
Old:
```ts
    "ui.nav.up",
    useCallback(() => {
      if (canGoUp) goUp();
    }, [canGoUp, goUp]),
    undefined,
```
New:
```ts
    "ui.nav.up",
    useCallback(() => {
      if (canGoUp) goUp();
    }, [canGoUp, goUp]),
    { preventDefault: true, yieldWhenConsumed: true },
```

Laws: copy the new `yielding` block of `S/🧪️tests/🧫️fixtures/⌨️window-scope/🔣️.json` and the assertions of
`R/🧪️tests/⌨️window-scope/🟦️.ts` from `Z/integration-4`.

## 2. Shortcuts that cannot be typed

### `E/🎨️cell-format/🦀️.rs`

Cmd+Shift+3/4/5 are macOS screenshot keys and `~` cannot be typed on German keyboards. Excel uses Control on every platform.
Replace these seven strings (each occurs once):

| Old | New |
|---|---|
| `"mod+shift+~"` | `"ctrl+shift+~,ctrl+shift+0"` |
| `"mod+shift+1"` … `"mod+shift+6"` | `"ctrl+shift+1"` … `"ctrl+shift+6"` |

### `E/🎮️commands/lines.rs`

`=` needs Shift on German keyboards.

Old:
```rust
            "insert-rows" => command.with_keys("mod+alt+="),
```
New:
```rust
            "insert-rows" => command.with_keys("mod+alt+=,mod+alt+shift+="),
```

### `R/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`

On macOS, Option changes `event.key`, so no app chord with `alt` ever matched.

Old:
```ts
  if (needsShift && /^[0-9]$/u.test(key) && event.code === `Digit${key}`) return true;
```
New:
```ts
  if (needsShift && /^[0-9]$/u.test(key) && event.code === `Digit${key}`) return true;
  if (needsAlt && event.metaKey) {
    const physical = key === "-" ? "Minus" : key === "=" ? "Equal" : /^[0-9]$/u.test(key) ? `Digit${key}` : /^[a-z]$/iu.test(key) ? `Key${key.toUpperCase()}` : null;
    if (physical !== null && event.code === physical) return true;
  }
```

## 3. Typing next to a table changes it on a protected sheet

### `E/🗃️data/tables.rs`

Old:
```rust
    if tables_of(snapshot, &part).is_empty() {
        return plan;
    }
    let mut after = snapshot.clone();
```
New:
```rust
    if tables_of(snapshot, &part).is_empty() || super::super::cell_rules::protection_refuses(snapshot, sheet, None) {
        return plan;
    }
    let mut after = snapshot.clone();
```
