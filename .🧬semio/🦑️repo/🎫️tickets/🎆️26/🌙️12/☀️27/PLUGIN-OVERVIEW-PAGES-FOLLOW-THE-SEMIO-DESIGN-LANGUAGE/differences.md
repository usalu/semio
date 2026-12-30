# Overview pages compared with staffage

Compared on 2026-12-27: the wfc overview of the first release build (`127.0.0.1:8791`) and `https://staffage.semio-tech.com/` (the staffage source does not start in this checkout, three modules it imports are missing). Staffage values are computed styles at 1440 px unless stated.

| Aspect | Overview page before | Staffage |
| --- | --- | --- |
| Width | centred column of 64rem | full window, flush to its edges |
| Surface | flat `dark` / `light` | overview on the `dialog` level (base mixed 14 % towards the foreground), chips on `menu`, navbar on `panel` glass |
| Navbar | page header with a 24 px title, 44 px framed buttons with gaps | 28.8 px band (44 px on touch), home cell in the active colour, cells that share one hairline |
| Type | 16 px text, 18 px names, 24 px title | 11.2 px text in muted foreground, 12.8 px names, serif title only on phones (27 px) |
| Cards | separate boxes, 16 px gap, 12 px padding | no gaps: neighbours share one hairline, 6.4 px padding |
| Card title | underlined text under the picture | glass chip with icon and name in the top left corner |
| Card action | none visible | `› Explore` chip in the bottom right corner |
| Facts | paragraph above the cards | muted chip in the bottom left corner |
| Border | `gray-400` in light, a mark colour in dark | `borderNormal`, 1 px |
| Hover | accent colour on the border | whole frame and its chips take `borderEmphasized`, controls take `hoverInteractiveFill` |
| Focus | 3 px accent outline outside the box | stroke on the shared line in the focus stroke colour |
| Language | full names, selected is inverted foreground | `EN` / `DE` cells, selected on `activeBase` |
| Appearance | follows the stored choice, no control | control in the navbar |
| Pictures | coloured illustrations on own backgrounds (sky blue, `#0b1d26`, `#dbe7ee`, `#eef4f1`), one look in both appearances | line drawings in the foreground colour, filled with the base colour, on the card's own surface; follow the appearance |
| Icons | own coloured site icons, none in cards | 24 px line icons of the shared catalogue |
| Motion | none | 150 ms colour transitions, none with reduced motion |
| Phone | cards with picture beside text | full-width rows: icon, name, picture, chevron, on the base level |
| Values | own hex values and rem sizes in the page | tokens |

## Which page the other plugins show

`gis`, `fem`, `puzzle`, `procedural`, `nest`, `process`, `stdio-pdf`, `remodel`, `energy`, `draw`, `note`, `stdio-gltf`, `sourcing` and `cad` declare no site, so they have no overview page: a build opens one editor. `forms` names a site declaration that does not exist yet.
A site with one editor serves that editor at its root and shows the shared page only for an unknown address (`404.html`).
