---
name: ui
kind: user
---

# ui

The `ui` bundle holds the shared interface layer consumed across semio's framework-facing packages: the `js/react` design system (components and Storybook source), the `styling` token pipeline (generated JS/Rust/Python/.NET/Tailwind theme output from a shared source), the `wgpu` widget primitives, and vendored `asset` fonts, icons, and cursors.

## Editor conventions

| Scope | Persistent choice during interaction | Invocation | Test entry point |
| --- | --- | --- | --- |
| App instance | Tool | Command | `dispatch_fixture_app_command` |
| Window instance | Utility | Action | `dispatch_fixture_action` |

Resolve the addressed window before handling a gesture. Its utility takes precedence over the app tool. An explicit clear allows the app tool to apply again. Keep the camera, pointer capture, previews and unfinished gestures with that window. In a split-view test, arm one tool, select a utility in one pane, switch focus and cancel the local gesture. Check that the sibling still has the tool and its own unfinished work. See the [fixture dispatch helpers](../../🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs).

Use [SharedBorderRow](🧱️elements/🪢️SharedBorderRow/🟦️.tsx) and `SharedBorderRowCell` to give adjacent controls one divider. Set `framed={false}` when a parent owns the perimeter. Keep padding inside cells. Use `wrap` when the row can grow and `scrollable` for a fixed toolbar. Give long content its own [scroll region](🧱️elements/📜️Scrollable/) and use [disclosures](🧱️elements/↕️Collapsible/) for optional details. Verify focus visibility with long translations at narrow widths.

## Konventionen für Editoren

Werkzeuge und Befehle gelten für die gesamte App-Instanz. Hilfswerkzeuge und Aktionen gehören zum jeweiligen Fenster. Das Hilfswerkzeug des adressierten Fensters hat Vorrang. Nach dem Abwählen gilt dort wieder das Werkzeug der App. Kamera, Zeigererfassung, Vorschau und laufende Gesten bleiben im jeweiligen Fenster. Prüfe in einer geteilten Ansicht, dass Fokuswechsel und Abbruch die Arbeit im anderen Fenster erhalten.

Benachbarte Zellen teilen sich eine Trennlinie. Zeichnet das übergeordnete Element den Rahmen, verwende `framed={false}`. Abstände gehören in die Zellen. Verwende `wrap` für mehrzeilige Gruppen und `scrollable` bei fester Höhe. Lange Inhalte erhalten einen eigenen Scrollbereich, ergänzende Details lassen sich ein- und ausklappen. Prüfe bei langen Übersetzungen und geringer Breite, ob der Tastaturfokus sichtbar bleibt.
