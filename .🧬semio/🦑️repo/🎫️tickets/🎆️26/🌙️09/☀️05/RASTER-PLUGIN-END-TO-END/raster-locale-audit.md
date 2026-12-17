# Raster React Locale Audit

Read-only source audit; no browser, builds, or product changes were performed. The active shared tree can change while acceptance runs.

## Public locale selection

The React shell selects its initial language from a lock, persisted preference, requested locale, or browser language, in that order; if none resolves it displays a language picker. See `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx:144`. A user can select German through Settings → Language (control ID `framework.settings.language`; `📌️ChromePanels/⚙️settings-general/🟦️.tsx:173`) or the `os.setLocale` command, unless locale is locked. The dev boot forwards `VITE_SEMIO_LOCKED_LOCALE`; do not lock English for this check.

## Raster labels

`✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️app-assembly/🦀️.rs:253` declares tool names and shortcuts: Wand Select / Zauberstabauswahl (W), Brush / Pinsel (B), Bucket / Farbeimer (G). Tool options are built by `🎭️modes/✏️edit/🛠️tools/🦀️.rs`: brush and eraser share brush + target groups; bucket and wand share fill + target groups. Their labels come from `🗣️terminology/🦀️.rs:75`: Size / Größe, Opacity / Deckkraft, Hardness / Härte, Foreground / Vordergrund, Edit target / Bearbeitungsziel, Tolerance / Toleranz, and Bucket / Farbeimer. Both native and reuse terminology declare these pairs. The wand fill group is headed Tolerance / Toleranz, rather than a separate Wand heading.

The React Tasks panel has explicit English and German translations in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧵️TaskManager/🟦️.tsx:128`, including task cancel and progress strings. The panel text and the individual task title originate from separate sources; inspect both during an actual running operation. Source inspection alone does not establish that every runtime task title or stage is translated, nor actual fallback behavior.

## Lightweight browser acceptance

After the currently active tests finish, use the already running normal React dev instance, with no build and no English locale lock. Open Raster through the public shell, open Settings → Language and choose Deutsch; alternatively use a clean browser context configured with German as its language. Dismiss any introduction and open a Raster document. Select B, G, W in turn and check the accessible tool names and option labels listed above. Start an operation long enough to show Tasks and inspect its title, progress, and cancel control in German. Repeat with English and compare. Record the URL, exact steps and observations; this audit did not establish a specific running instance URL or prove the browser interaction. If no server is already running, use the repository's existing dev serve workflow through `repo`; do not launch Vite directly.
