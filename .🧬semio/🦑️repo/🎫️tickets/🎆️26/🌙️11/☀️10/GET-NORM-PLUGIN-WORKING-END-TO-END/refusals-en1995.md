# EN 1995: drafts of the typed refusals (2026-12-23)

Drafts only; nothing in the code changes by them. 36 texts at 42 places, plus 1 by hand. Data for `rustB-refusal-apply.py`: `en1995-refusal-texts.json`; both files are written and checked by `en1995-refusal-texts.py` (literal, line, declared input keys, variables, equal placeholders, no refusal left out). Files are below `🧬️schema/⚖️kernel`. `{label}`, `{offers}` and `{unit}` as in `refusal-type-guide-2026-12-23.md`.

| File:line | Code | Fields | English | German | Note |
|---|---|---|---|---|---|
| `📇️catalogue:44`<br>`📇️catalogue:65` | `input.missing` | `{key}` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt | same as `Refusal::missing(key)` |
| `📇️catalogue:45` | `input.whole-number` | `{key}` | “{label}” must be a whole number | „{label}“ muss eine ganze Zahl sein | classes and counts of `WHOLE_INPUTS` |
| `⚖️kernel:45` | `input.not-offered` | `duration` | “{s}” is not offered for “{label}”{offers} | „{s}“ wird für „{label}“ nicht angeboten{offers} | today it says missing, but the class is entered and unknown |
| `📇️catalogue:147` | `input.missing-any` | `category`, `psi_2` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} |  |
| `📇️catalogue:149` | `input.not-offered` | `category` | “{category}” is not offered for “{label}”{offers} | „{category}“ wird für „{label}“ nicht angeboten{offers} |  |
| `📇️catalogue:385` | `catalogue.unknown-entry` | – | There is no catalogue entry {entry_id} | Den Katalogeintrag {entry_id} gibt es nicht | no entry, so no input and no label |
| `📇️catalogue:449` | `value.k-mod-not-given` | `sc` | The standard gives no k_mod for this material in the entered service class | Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an |  |
| `🧱️cross-sections:38` | `value.k-mod-not-given` | `sc` | The standard gives no k_mod for this material in the entered service class | Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an |  |
| `⚖️kernel/🔩️connections:236` | `value.k-mod-not-given` | `sc`, `class_2` | The standard gives no k_mod for the material of member 2 in the entered service class | Für den Werkstoff von Bauteil 2 gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an |  |
| `🧱️cross-sections:58` | `value.k-def-not-given` | `material`, `sc` | The standard gives no k_def for this material in the entered service class | Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_def an |  |
| `🛋️serviceability:109` | `value.k-def-not-given` | `sc` | The standard gives no k_def for this material in the entered service class | Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_def an |  |
| `📇️catalogue:479` | `value.gamma-m-not-given` | `class` | The standard gives no partial factor γ_M for the material of this strength class | Für den Werkstoff dieser Festigkeitsklasse gibt die Norm keinen Teilsicherheitsbeiwert γ_M an |  |
| `📇️catalogue:467` | `input.not-offered` | `class` | “{class}” is not offered for “{label}”{offers} | „{class}“ wird für „{label}“ nicht angeboten{offers} |  |
| `🧱️cross-sections:15`<br>`🧱️cross-sections:34`<br>`🧱️cross-sections:78` | `input.not-offered` | `class` | “{class}” is not offered for “{label}”{offers} | „{class}“ wird für „{label}“ nicht angeboten{offers} |  |
| `⚖️kernel/🔩️connections:235` | `input.not-offered` | `class_2` | “{class}” is not offered for “{label}”{offers} | „{class}“ wird für „{label}“ nicht angeboten{offers} |  |
| `⚖️kernel/🔩️connections:125` | `value.class-without-density` | `{class}` | No density is known for the entry under “{label}”{offers} | Für die Angabe unter „{label}“ ist keine Rohdichte bekannt{offers} | `class` is the input key here (`class` or `class_2`), declared by T-70 to T-73 |
| `🔥️fire:372`<br>`🧩️components:356` | `value.lamination-class` | `class` | The strength class of the laminations does not exist{offers} | Die Festigkeitsklasse der Lamellen gibt es nicht{offers} |  |
| `📇️catalogue:527` | `input.no-cross-section` | `b`, `h` | The cross-section has no area; enter values greater than 0 for: {label} | Der Querschnitt hat keine Fläche; Werte größer als 0 angeben für: {label} | today it says missing, but both are entered and one is 0 or negative; `area`, `i_y`, `w_y` are not declared by these entries |
| `🧱️cross-sections:50` | `value.gamma-m-not-given` | `material` | The standard gives no partial factor γ_M for the material {material} | Für den Werkstoff {material} gibt die Norm keinen Teilsicherheitsbeiwert γ_M an |  |
| `🧱️cross-sections:217` | `input.inconsistent` | `v_point`, `v` | The shear force at the support must not exceed the design shear force | Die Querkraft am Auflager darf die Bemessungsquerkraft nicht überschreiten |  |
| `🧱️cross-sections:223` | `input.negative` | `v` | “{label}” must not be negative | „{label}“ darf nicht negativ sein |  |
| `⚖️kernel/📐️stability:166` | `input.missing-any` | `l`, `lef` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} | both the span and the effective length are missing here |
| `🪚️varying-sections:159` | `input.moment-line` | `l`, `load_case` | The moment along the member is unknown; enter the span and a load case with a known moment line | Der Momentenverlauf des Bauteils ist unbekannt; die Spannweite und einen Lastfall mit bekannter Momentenlinie angeben | by hand: `let unknown` is used by two `ok_or`; make it a closure `let unknown = || Refusal::new(..)` and call `ok_or_else(unknown)` |
| `🪚️varying-sections:334` | `input.notch` | `h_ef`, `h`, `x` | The effective depth must be greater than 0 and at most the depth, and the notch offset must not be negative | Die wirksame Höhe muss größer als 0 und höchstens so groß wie die Höhe sein, und der Ausklinkungsabstand darf nicht negativ sein |  |
| `🛋️serviceability:53` | `value.no-deflection` | `load_case` | For the load case {case} there is only a moment line and no deflection; choose a single-span or cantilever load case | Für den Lastfall {case} gibt es nur eine Momentenlinie und keine Durchbiegung; einen Lastfall für einen Einfeld- oder Kragträger wählen |  |
| `🔥️fire:51` | `value.no-charring-rate` | `class` | No charring rate is known for the material of this strength class | Für den Werkstoff dieser Festigkeitsklasse ist keine Abbrandrate bekannt |  |
| `🔥️fire:63` | `value.no-charring-rate` | `char_material` | No charring rate is known for this material{offers} | Für diesen Werkstoff ist keine Abbrandrate bekannt{offers} |  |
| `🔥️fire:109`<br>`🔥️fire:268` | `input.missing-any` | `m_fi`, `n_c_fi`, `n_t_fi` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} |  |
| `🔥️fire:369`<br>`🧩️components:350` | `input.out-of-range` | `n_layers` | “{label}” must be at least 1 | „{label}“ muss mindestens 1 sein | today it says missing, but it is entered as 0 |
| `⚖️kernel/🔩️connections:326` | `input.missing-any` | `a1`, `a2`, `a3t`, `a3c`, `a4t`, `a4c` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} |  |
| `⚖️kernel/🔩️connections:445` | `input.missing-any` | `f_90_ed`, `a_net_t`, `a_net_v`, `f_ed` | Enter the force perpendicular to the grain for splitting, or both net areas and the design force for block shear | Für das Aufspalten die Kraft quer zur Faser angeben oder für das Blockscherversagen beide Nettoflächen und die Bemessungskraft |  |
| `⚖️kernel/🔩️connections:530` | `input.missing` | `rho_m1` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt | same as `Refusal::missing("rho_m1")` |
| `🧩️components:283` | `input.missing-any` | `f_f_rd`, `b_i`, `h`, `s`, `f_d`, `l_dia`, `q_v_rd` | For a wall, enter the fastener capacity, the panel width, the height and the fastener spacing; for a floor or roof, enter the diaphragm force, length and shear capacity | Für eine Wand die Tragfähigkeit des Verbindungsmittels, die Tafelbreite, die Höhe und den Verbindungsmittelabstand angeben; für eine Decke oder ein Dach Scheibenkraft, Scheibenlänge und Schubtragfähigkeit |  |
| `🧩️components:397` | `input.not-offered` | `system` | “{system}” is not offered for “{label}”{offers} | „{system}“ wird für „{label}“ nicht angeboten{offers} |  |
| `⚖️kernel/🌉️bridges:111` | `input.missing` | `ds1`, `n1` | Enter at least one load block with its stress range and number of cycles | Mindestens einen Lastblock mit Spannungsschwingbreite und Lastspielzahl angeben |  |
| `⚖️kernel/🌉️bridges:163` | `input.missing-any` | `span_m`, `ds1`, `sigma_p_0`, `f_v_rk` | Enter the values of at least one bridge check; each check starts with one of these: {label} | Die Werte mindestens eines Brückennachweises angeben; jeder Nachweis beginnt mit einer dieser Eingaben: {label} |  |

## By hand

- `📇️catalogue`, `choice`: "{key} must be {} or {last}" becomes `Err(Refusal::not_offered(key, entered))`; the script cannot place a `format!` with arguments.
- `📇️catalogue`, `evaluate_case`: the own remedy code goes, that is `REFUSED_INPUTS`, `refused_inputs` and the `Err(reason)` arm; `refusal.row::<En1995Cases>(base, e.id, Some(&case.id))` replaces them.
- `📐️stability` and `🧱️cross-sections` keep their evaluators; only the signatures change.

## Tests that read the reason text

In `🧬️schema/🧪️tests/⚖️compliance/🦀️.rs`: `a_refused_case_is_explained_in_both_languages_and_names_its_inputs`, `a_tapered_beam_is_governed_at_the_section_of_its_moment_line_and_not_at_midspan`, the T-104 check of "missing input beta_n" and the two loops over refused choices. They then read `code` and `fields`.
