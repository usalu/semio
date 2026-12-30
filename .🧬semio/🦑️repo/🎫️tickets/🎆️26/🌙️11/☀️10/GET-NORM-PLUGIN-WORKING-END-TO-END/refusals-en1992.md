# EN 1992: refusal texts for the typed `Refusal` (23 December)

Installed on 23 December 17:56, see `norm-en1992-2026-12-22.md`; the table shows the drafts. Format and placeholders after `refusal-type-guide-2026-12-23.md`. The table and `en1992-refusal-texts.json` hold the same rows. Paths are below `🧬️schema/💡️inferences/⚖️checks`, lines as in live on 23 December, 17:40.

Status is the row the registry of EN 1992 shows: **open**; **failed**, when the section certainly cannot carry the entered actions; **not applicable**; **no confirmed rule**, which is open too but advises a separate verification.

| Place | Status | code | fields | EN | DE |
|---|---|---|---|---|---|
| `📇️catalogue/🦀️.rs:93`, `📇️catalogue/🦀️.rs:116`, `📇️catalogue/🦀️.rs:129` | open | `input.missing` | `{key}` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt |
| `📇️catalogue/🦀️.rs:97` | open | `input.out-of-range` | `{key}` | “{label}” must be greater than 0{unit} | „{label}“ muss größer als 0{unit} sein |
| `📇️catalogue/🦀️.rs:189` | open | `input.out-of-range` | `{key}` | “{label}” must be at least {least}{unit} and at most {most}{unit} | „{label}“ muss mindestens {least}{unit} und höchstens {most}{unit} sein |
| `📇️catalogue/🦀️.rs:199` | open | `input.whole-number` | `{key}` | “{label}” must be a whole number | „{label}“ muss eine ganze Zahl sein |
| `📇️catalogue/🦀️.rs:204` | open | `input.out-of-range` | `{key}` | “{label}” must be at least 1{unit} | „{label}“ muss mindestens 1{unit} sein |
| `🗄️registry/🦀️.rs:42` | open | `catalogue.unknown-entry` | none | The catalogue has no entry {entry_id} | Der Katalog hat keinen Eintrag {entry_id} |
| `🧵️prestress-and-fatigue/🦀️.rs:96` | no confirmed rule | `rule.prestress-scatter` | none | The program has no r_sup and r_inf of 5.10.9(1) for this annex; the check is not decided | Das Programm hat für diesen Anhang kein r_sup und r_inf nach 5.10.9(1); der Nachweis ist nicht entschieden |
| `🧵️prestress-and-fatigue/🦀️.rs:144` | open | `result.uncracked-fatigue` | `m_max` | The largest moment gives no cracked section, so there is no steel stress range | Das größte Moment ergibt keinen gerissenen Querschnitt, daher gibt es keine Spannungsschwingbreite |
| `🧵️prestress-and-fatigue/🦀️.rs:160`, `🧵️prestress-and-fatigue/🦀️.rs:165`, `🧵️prestress-and-fatigue/🦀️.rs:210` | open | `input.not-offered` | `kind` | This value is not offered for “{label}”{offers} | Dieser Wert wird für „{label}“ nicht angeboten{offers} |
| `🧵️prestress-and-fatigue/🦀️.rs:180` | open | `input.missing-stress-range` | `delta_sigma_equ`, `ranges`, `cycles` | Enter the damage-equivalent stress range, or stress ranges with their numbers of cycles | Die schadensäquivalente Schwingbreite angeben, oder Schwingbreiten mit ihren Lastspielzahlen |
| `🧩️annex-parts/🦀️.rs:107` | failed | `resistance.flange-moment` | `bimoment` | The flange section cannot carry the lateral moment | Der Gurtquerschnitt kann das Quermoment nicht aufnehmen |
| `🧩️annex-parts/🦀️.rs:139` | open | `input.lever-arm` | `h`, `a` | The lever arm h − 2a must be positive | Der Hebelarm h − 2a muss positiv sein |
| `🪝️fastenings/🦀️.rs:14` | open | `series.anchors-unequal` | `ax`, `ay` | Every anchor needs both coordinates; one of these lists is shorter: {label} | Jeder Dübel braucht beide Koordinaten; eine dieser Listen ist kürzer: {label} |
| `🪝️fastenings/🦀️.rs:188` | open | `input.missing-any` | `n_rd_s`, `v_rd_s`, `n_rd_p`, `n_rd_c`, `n_rd_sp`, `n_rd_cb`, `v_rd_c`, `v_rd_cp` | Enter the resistances to steel failure or to concrete failure | Die Widerstände gegen Stahlversagen oder gegen Betonversagen angeben |
| `🪝️fastenings/🦀️.rs:196` | not applicable | `check.no-tension-anchor` | `ni` | No anchor is in tension | Kein Dübel steht unter Zug |
| `🔗️detailing/🦀️.rs:126` | no confirmed rule | `rule.welded-link` | `shape` | The program has no confirmed rule for links anchored by welded transverse bars; the anchorage is not verified | Das Programm hat keine bestätigte Regel für Bügel, die mit angeschweißten Querstäben verankert sind; die Verankerung ist nicht nachgewiesen |
| `🕳️punching-and-struts/🦀️.rs:64` | open | `input.not-offered` | `position` | This value is not offered for “{label}”{offers} | Dieser Wert wird für „{label}“ nicht angeboten{offers} |
| `🕳️punching-and-struts/🦀️.rs:561` | open | `input.truss` | `member_i`, `member_j`, `support_node`, `support_dof` | The truss is unstable or not statically determinate | Das Fachwerk ist instabil oder nicht statisch bestimmt |
| `🏛️analysis-models/🦀️.rs:146` | failed | `resistance.normal-force` | `n_ed` | The section cannot carry the normal force N_Ed | Der Querschnitt kann die Normalkraft N_Ed nicht aufnehmen |
| `🏛️analysis-models/🦀️.rs:220` | failed | `resistance.no-load` | `n_ed`, `l0`, `e0` | The column cannot carry any load with this length and eccentricity | Die Stütze kann mit dieser Länge und Ausmitte keine Last aufnehmen |
| `🌉️bridges-and-liquid/🦀️.rs:41` | open | `input.not-offered` | `tendon_kind` | This value is not offered for “{label}”{offers} | Dieser Wert wird für „{label}“ nicht angeboten{offers} |
| `🪟️serviceability/🦀️.rs:57` | open | `input.missing-steel-stress` | `sigma_s`, `fyk`, `sigma_p`, `fpk`, `fp01k` | Enter the steel stress with its yield strength, or the tendon stress with both strengths | Die Stahlspannung mit der Streckgrenze angeben, oder die Spannstahlspannung mit beiden Festigkeiten |
| `🪟️serviceability/🦀️.rs:130` | open | `input.outside-table-7-2` | `sigma_s`, `wk_lim` | For this crack width the steel stress lies outside Tables 7.2N and 7.3N | Für diese Rissbreite liegt die Stahlspannung außerhalb der Tabellen 7.2N und 7.3N |
| `🪟️serviceability/🦀️.rs:249` | open | `result.uncracked` | `m_qp` | The section is not cracked: w_k = 0 | Der Querschnitt ist nicht gerissen: w_k = 0 |
| `🪟️serviceability/🦀️.rs:252` | open | `input.missing-any` | `m_qp`, `sigma_s` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} |
| `🧱️materials-and-time/🦀️.rs:165`, `🧱️materials-and-time/🦀️.rs:174` | open | `input.out-of-range` | `fck` | EN 1992-1-1 applies up to f_ck = {FCK_SCOPE_MAX}{unit} | EN 1992-1-1 gilt bis f_ck = {FCK_SCOPE_MAX}{unit} |
| `🧱️materials-and-time/🦀️.rs:397`, `🧱️materials-and-time/🦀️.rs:412` | open | `input.not-offered` | `exposure` | This value is not offered for “{label}”{offers} | Dieser Wert wird für „{label}“ nicht angeboten{offers} |
| `🔥️fire-design/🦀️.rs:56` | open | `input.not-offered` | `kind` | This value is not offered for “{label}”{offers} | Dieser Wert wird für „{label}“ nicht angeboten{offers} |
| `🔥️fire-design/🦀️.rs:124`, `🔥️fire-design/🦀️.rs:155` | open | `input.inconsistent` | `b`, `h` | These inputs do not fit together: {label} | Diese Eingaben passen nicht zusammen: {label} |
| `🔥️fire-design/🦀️.rs:200` | failed | `resistance.normal-force-fire` | `n_ed_fi` | The section cannot carry the normal force N_Ed,fi in fire | Der Querschnitt kann die Normalkraft N_Ed,fi im Brandfall nicht aufnehmen |
| `✂️shear-torsion/🦀️.rs:129` | open | `input.missing-any` | `z`, `d` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} |
| `✂️shear-torsion/🦀️.rs:371` | open | `input.stiffness-sum` | `stiffness` | The sum of the torsional stiffnesses must be positive | Die Summe der Torsionssteifigkeiten muss positiv sein |
| `📐️section-resistance/🦀️.rs:418` | open | `series.polygon` | `poly_y`, `poly_z` | The outline of the section needs at least three points | Der Querschnittsumriss braucht mindestens drei Punkte |
| `📐️section-resistance/🦀️.rs:496` | failed | `resistance.moment` | `m_ed` | The section cannot carry the moment: μ_Eds is above its maximum | Der Querschnitt kann das Moment nicht aufnehmen: μ_Eds liegt über dem Höchstwert |
| `📐️section-resistance/🦀️.rs:513` | open | `input.compression-steel` | `d2` | The compression steel lies on the tension side of the neutral axis; reduce d2 | Die Druckbewehrung liegt auf der Zugseite der Nulllinie; d2 verringern |
| `📐️section-resistance/🦀️.rs:574` | failed | `resistance.normal-force-biaxial` | `n_ed` | The section cannot carry the normal force N_Ed with biaxial bending | Der Querschnitt kann die Normalkraft N_Ed bei zweiachsiger Biegung nicht aufnehmen |
| `📐️section-resistance/🦀️.rs:600`, `📐️section-resistance/🦀️.rs:631` | failed | `resistance.normal-force` | `n_ed` | The section cannot carry the normal force N_Ed | Der Querschnitt kann die Normalkraft N_Ed nicht aufnehmen |
| `📐️section-resistance/🦀️.rs:629` | open | `series.tendons` | `t_y`, `t_z`, `t_a` | Enter the position and area of the tendons | Lage und Fläche der Spannglieder angeben |
| `📐️section-resistance/📐️section-geometry/🦀️.rs:336` | failed | `resistance.equilibrium` | `m_ed`, `n_ed` | The section cannot balance the moment and the normal force | Der Querschnitt kann Moment und Normalkraft nicht ins Gleichgewicht setzen |

## Not in the JSON, by hand

| Place | Status | code | fields | EN | DE |
|---|---|---|---|---|---|
| `🕳️punching-and-struts/🦀️.rs:27` | no confirmed rule | `rule.wall-end-perimeter` | `position` | The program has no confirmed rule for the control perimeter of a wall end; its punching, including any shear studs, is not verified | Das Programm hat keine bestätigte Regel für den Rundschnitt eines Wandendes; das Durchstanzen einschließlich vorhandener Dübel ist nicht nachgewiesen |
| `🕳️punching-and-struts/🦀️.rs:36` | no confirmed rule | `rule.round-edge-perimeter` | `position` | The program has no confirmed rule for the control perimeter of a round column at a free slab edge; its punching is not verified | Das Programm hat keine bestätigte Regel für den Rundschnitt einer runden Stütze am freien Plattenrand; ihr Durchstanzen ist nicht nachgewiesen |

- These two texts are constants that also serve the rows of a bounded result. The script would replace the text inside the constant and break it. The refusal is built where they are read, in `perimeter_position` and in the β of P-02.
- `🌉️bridges-and-liquid`, "no tightness limit": can never occur. LQ-03 takes its limit from a function it shares with LQ-01, as in `en1992-refusal-texts.patch`; the text goes.
- `🗄️registry/🕳️assumed-inputs`, "missing input(s) …": becomes one refusal `input.missing` with all missing keys as fields.

## Hand work that belongs to the texts

- `FCK_SCOPE_MAX` does not exist yet: M-01 and M-02 compare with a typed 90.0. One constant for the comparison and the text.
- `Refusal::Unsourced(en, de)` keeps its German argument after the script (B-08, column position); it takes the typed refusal alone. PR-07 moves from open to `Unsourced`.
- "section is uncracked" is recognised by its text in two places (`crack_width_m`, `sl06`); both compare the code `result.uncracked` instead. The text never reaches a refused row.
- An unknown column position becomes open instead of "no confirmed rule": it is a wrong value, not a missing rule.
- `ax`/`ay`: name only the shorter list in `fields`.

## Points for the shared type

- **PR-07 names no input.** For the German annex the registry has no r_sup and r_inf, so every PR-07 case is refused and nothing the user enters helps. The law asks for a remedy on every open row. EN 1992 keeps its remedy on the case ("verify this part separately"), so the law holds only while the row comes from the EN 1992 registry and not from `Refusal::row`.
- **Failed rows.** `Refusal::row` knows open and not applicable. EN 1992 also has failed (9 places) and the separate advice for "no confirmed rule", so it needs its own wrapper around the type.
- **`poly_y`, `poly_z`** are declared only by S-11, SG-01 and SG-02, but `section_of` also serves nine other entries. They can fail there only with an input the entry does not offer; `Refusal::copy` would then trip its debug assertion.
- **Whole number** has no constructor: `Refusal::new("input.whole-number", …)`, or one for all norms.
