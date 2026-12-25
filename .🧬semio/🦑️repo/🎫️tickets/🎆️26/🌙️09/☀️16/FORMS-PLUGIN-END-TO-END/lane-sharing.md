# Lane sharing (presentation and sharing)
`S` = forms `…/✳️any`. No Cargo.toml edited. Rust: written, not compiled. Browser: only the CSS harness below.

## Done
- Links: `#open=1.<deflate,base64url>[&p.<questionId>=<value>]`, fragment only, 32,000 chars, bounded inflate, EN/DE refusals; "Copy link" (`exportSnapshot` format `link`), command `openSharedLink` (remote images dropped, one undo, mode `fill`).
- Answers: honest note and "Download answer file" (format `answers`); `importTableFile` merges `forms.answers` (never a second id, never a design change).
- Phone layout: forms declare container roles `form`/`toolbar` (existing contract); CSS gives one column, 44 px targets, wrapping, sticky back/next.
- Theme: `FormsDefinition.theme` (accent, scheme, font, corners, logo, cover with alt) through JSON Schema, GraphQL, proto, sqlite, pack, diff, `changeFormSetting`, TS; inspector section; `patchForm` (now paged bound) takes pictures (≤ 12 KB); Try, Fill, viewer mount `ui.theme-scope`; accent raised to 3:1, text on it black or white.
- Fixed: document panel labels (`export_backup*`, `import_*`, `import_error`); play `🟦️.tsx` restored to its committed text (PlayShell had been cut out into a `⚛️play-shell.tsx` that never appeared).

## Ran
- `ts-tests.sh`: sqlite 19 (shared bytes rewritten), schemas 23, sharing 18, binary 4, transport 1, answering 6, theme 10 (colord), launch-link 18 (node:zlib); all pass.
- tsc with `T/lane-sharing-tsconfig.json` (link, theme host, forms TS): exit 0. ShellHost, ElementHosts, container.tsx, LayeredOverview, play: transpile check only.
- Phone CSS in the Browser pane at 320×560 on emitted markup: scrollWidth 320, smallest control 44, one column, actions in view while scrolled. The chromium test skips here (no Playwright Chromium).

## Framework files (all TS/CSS; shared files also carry other people's edits, take my hunks)
- new: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔗️launch-link/{🟦️.ts,🪝️hook/🟦️.ts,🧬️schema/🔣️.json,🧫️fixtures/🔣️.json,🧪️tests/🟦️.ts}`
- new: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎨️ThemeScopeHost/{🟦️.tsx,🌈️scope/🟦️.ts,🧫️fixtures/🔣️.json,🧪️tests/🟦️.ts}`
- new: `🧰️framework/🔨️modules/🖱️ui/🧪️tests/📱️form-phone-layout/{🟦️.ts,🧫️fixtures/🔣️.json}`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts` (launch-link copy), `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🟦️.tsx` (link hook)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts` (host extension), `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🪢️ElementHosts/🟦️.ts` (register theme host)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎛️control-port/container.tsx` (`data-ui-axis`)
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🥞️LayeredOverview/{🧰️pane-helpers/🟦️.ts,🟠️pane-styles/🟦️.tsx}`, `🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css`

## Open
- Not mine, would block the build: 14 `FormsLabels` fields still missing (kind_date_time, kind_email, kind_matrix, kind_phone, …).
- Untried in a browser with the built plugin: link open/copy, theme, pictures in the UI tree (512-byte chunks), file inputs in the inspector.
- Theme pictures can make a form too long for a link (refused with a message).
- wgpu: no launch links, no theme scope. Prefill links are typed by hand. A link replaces the open design without asking (undo restores).
