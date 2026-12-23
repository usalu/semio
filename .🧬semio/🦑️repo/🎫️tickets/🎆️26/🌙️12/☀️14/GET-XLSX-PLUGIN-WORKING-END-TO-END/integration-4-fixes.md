# Defects that also exist in Z/integration-4

Each old text occurs exactly once in the `Z/integration-4` file named. Z/integration-5 already holds its own form of all of them.

## 1. A typed percentage or date is rejected by a literal list such as `25%,50%`

File: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🛡️cell-rules/🦀️.rs`

Old:

````
list.split(',').any(|item| item.trim_start() == text || item.parse::<f64>().ok().is_some_and(|number| self.value == XlsxCellValue::Number(number)))
````

New:

````
list.split(',').map(str::trim_start).any(|item| item == text || item.parse::<f64>().ok().or_else(|| [Locale::En, Locale::De].into_iter().find_map(|locale| super::typed_entry::recognize(item, Some(locale))).map(|found| found.number)).is_some_and(|number| self.value == XlsxCellValue::Number(number)))
````

## 2. A fill drops table follow-ups that fail to replay without saying so

File: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🖌️fill/job.rs`

Old:

````
        self.mutations.truncate(authored + applied);
        xlsx_recalculation_emit(xlsx_recalculation_of(snapshot, self.working, self.mutations, host.environment.clone()), host.spoken)
````

New:

````
        let dropped = self.mutations.len() > authored + applied;
        self.mutations.truncate(authored + applied);
        let mut emit = xlsx_recalculation_emit(xlsx_recalculation_of(snapshot, self.working, self.mutations, host.environment.clone()), host.spoken);
        if dropped {
            let message = match host.spoken { Some(semio_ui_locale::Locale::De) => "Die Tabelle um diese Zellen konnte nicht erweitert werden.", _ => "The table around these cells could not be extended." };
            emit.effects.push(semio_plugin::kernel::Effect::Notify { message: message.into() });
        }
        emit
````

## 3. Insert rows has no chord on a German Mac

File: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/lines.rs`

Old:

````
command.with_keys("mod+alt+=,mod+alt+shift+=")
````

New:

````
command.with_keys("mod+alt+=,mod+alt+shift+=,mod+alt+]")
````

## 4. Delete rows has no chord on a German Mac

File: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/lines.rs`

Old:

````
command.with_keys("mod+alt+-")
````

New:

````
command.with_keys("mod+alt+-,mod+alt+/")
````

## 5. The chords above need their physical keys (1/2)

File: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`

Old:

````
    const physical = key === "-" ? "Minus" : key === "=" ? "Equal" : /^[0-9]$/u.test(key) ? `Digit${key}` : /^[a-z]$/iu.test(key) ? `Key${key.toUpperCase()}` : null;
````

New:

````
    const physical = PHYSICAL_PUNCTUATION_CODES[key] ?? (/^[0-9]$/u.test(key) ? `Digit${key}` : /^[a-z]$/iu.test(key) ? `Key${key.toUpperCase()}` : null);
````

## 6. The chords above need their physical keys (2/2)

File: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`

Old:

````
/** ⌨️ True when a keydown event matches one
````

New:

````
/** ⌨️ The `event.code` of punctuation a macOS Option chord names, after its US position. `]` and `/` are where a German keyboard has `+` and `-`. */
const PHYSICAL_PUNCTUATION_CODES: Readonly<Record<string, string>> = { "-": "Minus", "=": "Equal", "]": "BracketRight", "/": "Slash" };

/** ⌨️ True when a keydown event matches one
````

## Not patched here (design change, fixed in integration-5 only)

A cut clears its cells at once; pasting it into another open workbook whose sheet of the same name is empty there is taken for a move and rewrites that workbook's references to the empty range (`✏️editor/📋️clipboard/🦀️.rs`, `still_cut`).
