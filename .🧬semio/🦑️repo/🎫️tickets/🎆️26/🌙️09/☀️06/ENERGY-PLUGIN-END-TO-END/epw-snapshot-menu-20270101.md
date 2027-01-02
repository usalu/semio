# EPW snapshot export menu route

The existing command constructor assigns the `transfer` category, sets the arguments hidden, and the EPW manifest enables its palette visibility. `resolveCommands` includes the active app commands. `useSearchItems` publishes each palette-visible command to both search and the menu with its category; hidden arguments dispatch directly. `menuBarV1` places `transfer` under File, and `ShellMenuBar` renders the resulting entry using its localized command label. No second command or menu declaration is needed.

For desktop, the source-defined accessibility path is `menubar[aria-label=Menu bar]` → menu item `File` → menu item `Export snapshot Pack`; German is `Menüleiste` → `Datei` → `Momentaufnahme als Pack exportieren`. At widths 1023 px or less the `Menu` / `Menü` button contains the File / Datei submenu. F10 focuses the bar when the shell owns input; arrows and Enter provide menu navigation.

The neutral fixture records `transfer`, and the native manifest law checks its category and palette visibility. The real TypeScript menu mapper and an independent Ajv schema validated the fixture and File / Datei mapping in `20270101T085806851Z-88766-n2alx0`. This is source and mapper evidence, not a browser run. Native manifest law remains unrun while native resource admission is blocked.
