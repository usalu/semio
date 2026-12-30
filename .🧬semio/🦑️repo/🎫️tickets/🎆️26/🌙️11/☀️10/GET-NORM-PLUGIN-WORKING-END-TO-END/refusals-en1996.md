# EN 1996: refusal texts for the typed `Refusal { code, fields, en, de }` (23 Dec)

Wording for the conversion. Paths are below `🧬️schema/📇️masonry-catalogue`, lines as in live on 23 Dec, 17:15. Nothing here is installed. `{value}` is the entered value, `{n}` the number of the first missing element, counted from 1.

- `fields` holds input keys as the entry declares them (`bar_a_m2`, not `bar_a_m2.1`), so every row can offer its remedy.
- The texts use the labels of the input vocabulary, not the keys: the key is in `fields`. The choices are named by their labels too.
- Every refusal keeps the case open. None of them is "not applicable".

## The nine finds and `series.edges`

| Place | code | fields | EN | DE |
|---|---|---|---|---|
| `🦀️.rs:164` (M-02, M-03, M-20) | `value.unit-group` | `group` | The unit group {value} does not exist; enter 1, 2, 3 or 4. | Die Steingruppe {value} gibt es nicht; 1, 2, 3 oder 4 eingeben. |
| `🧪️materials:139` (M-07) | `value.execution-class` | `class` | The execution class {value} does not exist; enter 1, 2, 3, 4 or 5. | Die Ausführungsklasse {value} gibt es nicht; 1, 2, 3, 4 oder 5 eingeben. |
| `🧪️materials:59` (M-03) | `choice.head-joint` | `head_joint` | The head joint type "{value}" is unknown; choose filled or unfilled. | Die Stoßfugenart „{value}“ ist unbekannt; vermörtelt oder unvermörtelt wählen. |
| `🪵️shear-and-lateral:82` (M-21) | `choice.diaphragm` | `diaphragm` | The diaphragm type "{value}" is unknown; choose rigid or flexible. | Die Art der Deckenscheibe „{value}“ ist unbekannt; starr oder nachgiebig wählen. |
| `🌦️serviceability…:66` (M-61) | `choice.support` | `support` | The support condition "{value}" is unknown; choose simply supported, cantilever or continuous. | Die Lagerungsart „{value}“ ist unbekannt; frei drehbar, Kragarm oder durchlaufend wählen. |
| `🌦️serviceability…:110` (M-70) | `choice.chase-orientation` | `orientation` | The chase orientation "{value}" is unknown; enter vertical, horizontal or recess. | Die Schlitzrichtung „{value}“ ist unbekannt; vertical (vertikal), horizontal oder recess (Aussparung) eingeben. |
| `🪢️reinforced…:98` (M-42) | `series.bars-unequal` | the shorter one of `bar_y_m`, `bar_a_m2`; both when both are empty | Every bar needs a position and an area; the {missing} of bar {n} is missing. | Jeder Stab braucht eine Lage und eine Fläche; bei Stab {n} fehlt {missing}. |
| `🪵️shear-and-lateral:73` (M-21) | `series.walls-unequal` | every shorter one of `l_m`, `t_m`, `x_m`, `vrd_n`; all when all are empty | Every shear wall needs a length, a thickness, a position and a shear resistance; for wall {n} the {missing} is missing. | Jede Wandscheibe braucht Länge, Dicke, Lage und Querkrafttragfähigkeit; bei Wand {n} fehlt {missing}. |
| `🪵️shear-and-lateral:168` (M-31), `series.edges` | `series.edges` | `edges` | The edge code "{value}" is not valid; enter four letters for top, bottom, left and right, each F (free), S (simply supported) or X (fixed). | Der Randcode „{value}“ ist ungültig; vier Buchstaben für oben, unten, links und rechts eingeben, jeweils F (frei), S (gelenkig gelagert) oder X (eingespannt). |

`{missing}`:

| Key | EN | DE |
|---|---|---|
| `bar_y_m` | position | die Lage |
| `bar_a_m2` | area | die Fläche |
| `l_m` | length | die Länge |
| `t_m` | thickness | die Dicke |
| `x_m` | position | die Lage |
| `vrd_n` | shear resistance | die Querkrafttragfähigkeit |

Rule for the vectors: the longest one sets the number of elements (at least one). The text names the first missing element of the shortest vector, the first in the order above when several are equally short. `fields` lists all that are shorter than the longest.

The German sentence for `orientation` shows the words to type, because this input is free text and has no list of choices. With a list (`InputSpec::choice`) it would read like the others; the same holds for `system`.

## The other refusals of EN 1996

They have a German rule in the table today, but most of them name only the value and no input. They need a typed form too when the table disappears.

| Place | code | fields | EN | DE |
|---|---|---|---|---|
| `🦀️.rs:155` | `choice.unit-material` | `material` | The unit material "{value}" is unknown; choose clay, calcium silicate, concrete or autoclaved aerated concrete. | Das Steinmaterial „{value}“ ist unbekannt; Ziegel, Kalksandstein, Beton oder Porenbeton wählen. |
| `🦀️.rs:172` | `choice.mortar` | `mortar` | The mortar type "{value}" is unknown; choose general purpose, thin layer or lightweight mortar. | Die Mörtelart „{value}“ ist unbekannt; Normalmörtel, Dünnbettmörtel oder Leichtmörtel wählen. |
| `🧪️materials:131` (M-07) | `choice.situation` | `situation` | The design situation "{value}" is unknown; choose persistent, transient, accidental or seismic. | Die Bemessungssituation „{value}“ ist unbekannt; ständig, vorübergehend, außergewöhnlich oder Erdbeben wählen. |
| `🪵️shear-and-lateral:154` (M-30) | `choice.support` | `support` | The support condition "{value}" is unknown; choose pinned, simply supported, fixed or cantilever. | Die Lagerungsart „{value}“ ist unbekannt; gelenkig, frei drehbar, eingespannt oder Kragarm wählen. |
| `🌦️serviceability…:25` (M-60) | `choice.exposure` | `exposure` | The exposure class "{value}" is unknown; choose MX1, MX2, MX3, MX4 or MX5. | Die Expositionsklasse „{value}“ ist unbekannt; MX1, MX2, MX3, MX4 oder MX5 wählen. |
| `🌦️serviceability…:241` (M-95) | `choice.system` | `system` | The masonry system "{value}" is unknown; enter unreinforced, confined or reinforced. | Das Mauerwerkssystem „{value}“ ist unbekannt; unreinforced (unbewehrt), confined (eingefasst) oder reinforced (bewehrt) eingeben. |
| `🦀️.rs:135`, `:141`, `:144` | `input.missing` | the key | The input {label} is missing. | Die Eingabe {label} fehlt. |
| `🌦️serviceability…:130` (M-70) | `input.missing-any` | `t_m`, `bed_joint_m`, `overlap_m`, `pier_area_m2` | Enter at least one of these: wall thickness, bed joint thickness, unit overlap or pier area. | Mindestens eine dieser Eingaben angeben: Wanddicke, Lagerfugendicke, Überbindemaß oder Pfeilerfläche. |
| `🪵️shear-and-lateral:89` (M-21, flexible) | `series.shares-unequal` | `trib` when it is shorter, else `l_m`, `t_m`, `x_m`, `vrd_n` | Every shear wall needs a tributary share; {walls} walls and {shares} shares are entered. | Jede Wandscheibe braucht einen Einzugsanteil; eingegeben sind {walls} Wände und {shares} Anteile. |
| `🦀️.rs:312` | `catalogue.unknown-entry` | none | The catalogue has no entry {value}. | Der Katalog hat keinen Eintrag {value}. |

## What the tests need

These tests read the reason as a text today and have to read `fields` instead:
- `🧪️tests/📇️catalogue`: `no_design_case_hides_a_default` takes the input after "missing input ". `every_offered_choice_is_read_and_an_unknown_one_is_refused` looks for the entered value "not-offered" in the text; with the wording above this still holds.
- Good to add: for each row above, one refused case whose `fields` equals the column, whose German text differs from the English one, and whose fields are all declared by the entry.

A prepared but not installed version with such a test (`refusals_name_their_input_in_both_languages`) is described in the report `norm-en1996-2026-12-22.md`; it used the table and is dropped.
