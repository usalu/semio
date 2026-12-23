# 🍔️ Menu bar

## ❌ Failures and gaps first

- **Nothing here has been run or type-checked.**
- **The wgpu menu bar is written blind.** It crosses `📄️shell-docs` (entries), `🖍️shell-view-chrome` (buttons), `🖐️shell-pointer` (open, keys, activation), `🔀️shell-actions` and `🎛️shell-prefs`, using only dependencies these crates already have.
- wgpu navbar buttons are read off declared categories so painting resolves no command; a command of a mode only would not create its menu button.
- wgpu buttons have no `menubar` role in the accessibility mirror and no hover switching.
- Spawnable programs (`spawn.*`) stay in command search only.
- Commands whose category no menu names (the draw editor uses `document`) are listed under Actions / Aktionen.
- Hiding is a local-only preference of this device (`os.shell.menu-bar`), not part of the synchronised UI preferences.
- React shows one Menu button with submenus below 1024 px and on mobile.
- No written decision against a menu bar was found.

## ✅ Written

| Part | Where (under `🧰️framework`) |
|---|---|
| wgpu bar (in-window) | `📥️staging/{📄️docs,🖐️pointer}/🍔️menu-bar/`, buttons in `navbar_center_controls`, `os.toggleMenuBar` |
| Menu model, Rust and TypeScript | `🔨️modules/🛂️manifest/🍔️menu-bar/` |
| React bar: menu roles, roving tab stop, arrows, `Home`/`End`, `F10` | OS renderer `🧱️elements/🍔️MenuBar/🟦️.tsx` |
| Entries | the command-search items, now carrying `menu {category, controlId, shortcut}` |
| Shortcuts | `appShortcutRowsV1` of the shared catalogue plus user overrides |
| Hide / show | `os.toggleMenuBar` (command search and View menu), `🧱️elements/🍔️MenuBar/👁️visibility` |

## 🧪️ Tests (not run)

- `🔨️modules/🛂️manifest/🍔️menu-bar/🧪️tests/🟦️.ts` (bun, lodash as reference) and `🧪️tests/🦀️.rs`
- OS renderer `🧪️tests/🍔️menu-bar/🟦️.tsx` (vitest, registered in `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`)
