# Viewer Fixture Vocabulary (2026-12-08)

Replaced the `@@` placeholders in the handcrafted viewer fixtures `🔣️.json` of en1995, en1996 and en1999. Each vocabulary entry is a heading or a signature group title that the viewer's signature window renders in the given locale. The vocabulary test in each `🦀️.rs` asserts that every entry is contained in the rendered text.

Scope check: `@@` was found only in these three norms. din18599, en1997, en1998, din4108 and din16798 contain no `@@` in their handcrafted viewer fixtures or sources, so they were not changed.

Build-free: no cargo build or test run. The repo MCP server failed to connect, and no ticket tools were called.

## en1995 (`🪵️en1995/.../👁️viewer/🧪️tests/🖐️handcrafted/🔣️.json`)

Derived from `🖐️handcrafted/🦀️.rs` (`render_notch`, `render_kmod`, `render_fasteners`, `render_charring`). Each heading is the `render_signature_window` title, each group title is the `SignatureGroup` title.

| Role | Locale | Vocabulary entry | Source |
|---|---|---|---|
| notch | en | Member with end notch — EN 1995-1-1, 6.5.2 | `render_notch` heading |
| notch | en | Member and end notch (6.5.2) | `render_notch` group `geometry` |
| notch | de | Bauteil mit Endausklinkung — EN 1995-1-1, 6.5.2 | `render_notch` heading (de) |
| notch | de | Bauteil und Endausklinkung (6.5.2) | `render_notch` group `geometry` (de) |
| kmod | en | k_mod matrix — service class × load duration | `render_kmod` heading |
| kmod | en | Service class of the member (3.1.3) | `render_kmod` group `class` |
| kmod | de | k_mod-Matrix — Nutzungsklasse × Lasteinwirkungsdauer | `render_kmod` heading (de) |
| kmod | de | Nutzungsklasse des Bauteils (3.1.3) | `render_kmod` group `class` (de) |
| fasteners | en | Dowel and nail connection layout — EN 1995-1-1, Section 8 | `render_fasteners` heading |
| fasteners | en | Fasteners and distances (8.1, 8.3) | `render_fasteners` group `connection` |
| fasteners | de | Anordnung der Stabdübel und Nägel — EN 1995-1-1, Abschnitt 8 | `render_fasteners` heading (de) |
| fasteners | de | Verbindungsmittel und Abstände (8.1, 8.3) | `render_fasteners` group `connection` (de) |
| charring | en | Charring depth — EN 1995-1-2 | `render_charring` heading |
| charring | en | Fire design (EN 1995-1-2, 4.2) | `render_charring` group `design` |
| charring | de | Abbrandtiefe — EN 1995-1-2 | `render_charring` heading (de) |
| charring | de | Brandbemessung (EN 1995-1-2, 4.2) | `render_charring` group `design` (de) |

## en1996 (`🪨️en1996/.../👁️viewer/🧪️tests/🖐️handcrafted/🔣️.json`)

Derived from `🖐️handcrafted/🦀️.rs` (`render_elevation`, `render_reduction`, `render_eccentricity`, `render_lateral`).

| Role | Locale | Vocabulary entry | Source |
|---|---|---|---|
| elevation | en | Wall panel — openings and supports | `render_elevation` heading |
| elevation | en | Wall and supports (5.5.1.2) | `render_elevation` group `geometry` |
| elevation | de | Wandtafel — Öffnungen und Auflager | `render_elevation` heading (de) |
| elevation | de | Wand und Auflager (5.5.1.2) | `render_elevation` group `geometry` (de) |
| reduction | en | Slenderness reduction factor Φ | `render_reduction` heading |
| reduction | en | Φ at top, middle and bottom (6.1.2.2) | `render_reduction` group `phi` |
| reduction | de | Schlankheitsabminderung Φ | `render_reduction` heading (de) |
| reduction | de | Φ an Kopf, Mitte und Fuß (6.1.2.2) | `render_reduction` group `phi` (de) |
| eccentricity | en | Eccentricity at top, middle and bottom | `render_eccentricity` heading |
| eccentricity | en | Declared eccentricities | `render_eccentricity` group `declared` |
| eccentricity | de | Ausmitte an Kopf, Mitte und Fuß | `render_eccentricity` heading (de) |
| eccentricity | de | Angesetzte Ausmitten | `render_eccentricity` group `declared` (de) |
| lateral | en | Lateral loads on the wall panel | `render_lateral` heading |
| lateral | en | Wind and earth action (6.3) | `render_lateral` group `actions` |
| lateral | de | Horizontallasten auf die Wandtafel | `render_lateral` heading (de) |
| lateral | de | Wind- und Erddruckeinwirkung (6.3) | `render_lateral` group `actions` (de) |

## en1999 (`🪶️en1999/.../👁️viewer/🧪️tests/🖐️handcrafted/🔣️.json`)

Derived from `🖐️handcrafted/🦀️.rs` (`render_alloy`, `render_haz`, `render_buckling`).

| Role | Locale | Vocabulary entry | Source |
|---|---|---|---|
| alloy | en | Alloy and temper picker | `render_alloy` heading |
| alloy | en | Alloy and temper (3.2, Table 3.2) | `render_alloy` group `alloy` |
| alloy | de | Auswahl von Legierung und Zustand | `render_alloy` heading (de) |
| alloy | de | Legierung und Zustand (3.2, Tabelle 3.2) | `render_alloy` group `alloy` (de) |
| haz | en | Section with heat-affected zones | `render_haz` heading |
| haz | en | Plates of the section (6.1.6.3) | `render_haz` group `plates` |
| haz | de | Querschnitt mit Wärmeeinflusszonen | `render_haz` heading (de) |
| haz | de | Bleche des Querschnitts (6.1.6.3) | `render_haz` group `plates` (de) |
| buckling | en | Buckling classes and buckling curves | `render_buckling` heading |
| buckling | en | Cross-section class per plate (6.1.4, Table 6.2) | `render_buckling` group `classes` |
| buckling | de | Knickklassen und Knickkurven | `render_buckling` heading (de) |
| buckling | de | Querschnittsklasse je Blech (6.1.4, Tabelle 6.2) | `render_buckling` group `classes` (de) |

## Shared code used

- `📇️registry/.../🖐️handcrafted-workspace/🦀️.rs`: `blocks::body_key(variant, viewer, role)` builds `norm.<variant>.view.<role>` for the viewer body the test renders.
- `📇️registry/.../🖐️handcrafted-windows/🦀️.rs`: standard window labels (no vocabulary was taken from these, since the signature windows are the viewer's rendered text).
- `📇️registry/.../🧾️panels/🖐️handcrafted-signature/🦀️.rs`: `render_signature_window` renders the heading and the group titles as text nodes; `chrome(en, de, locale)` picks the locale text.
- Example snapshots (`🧬️schema/📸️snapshot`) contain the members, walls and connections that the signature windows need, so the headings are reached and not replaced by the "No member/wall/connection" fallback.

## Not verified

The test suites were not run, since the task forbids cargo builds. The check is by reading the code: each vocabulary string is a literal that the render functions pass to `chrome`, `render_signature_window`, or `SignatureGroup`.
