# EN 1990: refusal texts for the typed `Refusal { code, fields, en, de }` (23 Dec)

**Converted in live on 23 December.** The tables below are the drafts; lines and "Today" show the state before. Different from the drafts: entered text goes in with `with_value`, a FORM run without a design point names no input, and `refusals.json` compares `code` and `fields` (58 cases).

Drafts only; nothing here is installed. Format and constructors: `refusal-type-guide-2026-12-23.md`. The same rows are in `en1990-refusal-texts.json`. Paths are below `🧬️schema`, lines as in live on 23 December, after the two stricter refusals. "new" means `Refusal::new`; where a constructor fits, it is named and the texts equal its texts. Every refusal keeps the case open; none is "not applicable".

`en1990-refusal-texts.patch` is withdrawn (deleted): it extended the shared table.

## `💡️inferences/⚖️checks/📇️catalogue/🦀️.rs`

| Line | Today | code | fields | EN | DE | Call |
|---|---|---|---|---|---|---|
| 31, 47, 74, 408, 670 | `missing input {key}` | `input.missing` | `{key}` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt | `Refusal::missing(key)` |
| 48 | `missing inputs: {}` | `input.missing` | `{missing}` | These inputs are missing: {label} | Diese Eingaben fehlen: {label} | `Refusal::new("input.missing", &missing, …)`; `missing` is the list of all missing keys |
| 71 | `input {key} must be a whole number` | `input.whole-number` | `{key}` | “{label}” must be a whole number | „{label}“ muss eine ganze Zahl sein | new |
| 105, 116, 723, 730, 753, 759, 759, 808, 915, 921 | `missing input actions` | `input.missing` | `actions` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt | `Refusal::missing("actions")` |
| 266 | `unknown catalogue entry {entry_id}` | `catalogue.unknown-entry` | none | The design check {entry_id} does not exist | Den Bemessungsnachweis {entry_id} gibt es nicht | new; no entry, so no labels |
| 398 | `{name} must be a positive finite number` | `input.out-of-range` | `{name}` | “{label}” must be greater than 0{unit} | „{label}“ muss größer als 0{unit} sein | `Refusal::out_of_range(name, (Bound::Excluded(0.0), Bound::Unbounded))` |
| 408 | `{key} must be {} or {last}` | `input.not-offered` | `{key}` | “{value}” is not offered for “{label}”{offers} | „{value}“ wird für „{label}“ nicht angeboten{offers} | `Refusal::not_offered(key, value)`; the helpers `not_among`, `not_offered` and `offered` go; the text inputs `use`, `situations`, `material` and `analysis` have no choices in the vocabulary, see the hand table |
| 416 | `{name} must be within {lo}..{hi}` | `input.out-of-range` | `{name}` | “{label}” must be at least {lo}{unit} and at most {hi}{unit} | „{label}“ muss mindestens {lo}{unit} und höchstens {hi}{unit} sein | `Refusal::out_of_range(name, lo..=hi)` |
| 420 | `input {name} must not be negative` | `input.out-of-range` | `{name}` | “{label}” must be at least 0{unit} | „{label}“ muss mindestens 0{unit} sein | `Refusal::out_of_range(name, 0.0..)` |
| 480 | `missing input situations` | `input.missing` | `situations` | The input “{label}” is missing | Die Eingabe „{label}“ fehlt | `Refusal::missing("situations")` |
| 501 | `{key} must be finite` | `input.not-finite` | `{key}` | “{label}” must be a finite number | „{label}“ muss eine endliche Zahl sein | new |
| 513 | `Enter a nonnegative coefficient of variation with a defined mean` | `value.mean-zero` | `g_mean` | With a mean value of 0, a coefficient of variation gives no scatter; enter a mean value other than 0 | Bei einem Mittelwert von 0 ergibt ein Variationskoeffizient keine Streuung; einen Mittelwert ungleich 0 eingeben | new |
| 521 | `Enter finite characteristic bounds in ascending order` | `value.bounds-order` | `g_prescribed_lower`, `g_prescribed_upper` | The lower characteristic value must not be greater than the upper one | Der untere charakteristische Wert darf nicht größer als der obere sein | new; only for prescribed bounds; an infinite result of the normal distribution is `Refusal::inconsistent(&["g_mean", "v_g"])` |
| 539 | `Enter a positive annual-maximum mean, a nonnegative variation and a fractile probability between zero and one` | `input.out-of-range` | `q_probability` | “{label}” must be greater than 0 and less than 1 | „{label}“ muss größer als 0 und kleiner als 1 sein | `Refusal::out_of_range("q_probability", (Bound::Excluded(0.0), Bound::Excluded(1.0)))`; mean and variation are checked before |
| 543 | `q_mean must be finite` | `input.inconsistent` | `q_mean`, `q_cov` | These inputs do not fit together: {label} | Diese Eingaben passen nicht zusammen: {label} | `Refusal::inconsistent(&["q_mean", "q_cov"])`; only when the result overflows |
| 551 | `missing inputs: g_value_basis or q_value_basis` | `choice.no-action` | `g_value_basis`, `q_value_basis` | Both are set to “no action”; choose a basis for at least one: {label} | Beide stehen auf „keine Einwirkung“; für mindestens eine eine Grundlage wählen: {label} | new |
| 558, 818, 843 | `unknown ψ category {category}` | `value.psi-category` | `category` | The action category “{category}” is not in the ψ tables | Die Einwirkungskategorie „{category}“ steht nicht in den ψ-Tabellen | new |
| 559 | `missing input category` | `input.missing-any` | `category`, `psi0`, `psi1`, `psi2` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} | `Refusal::missing_any(&["category", "psi0", "psi1", "psi2"])` |
| 580 | `missing inputs: gamma_m or material` | `input.missing-any` | `gamma_m`, `material` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} | `Refusal::missing_any(&["gamma_m", "material"])` |
| 581 | `missing input gamma_m` | `input.missing` | `gamma_m` | For another material, enter the partial factor: {label} | Für einen anderen Werkstoff den Teilsicherheitsbeiwert eingeben: {label} | new |
| 665 | `row {row:?} needs first:second` | `series.row-form` | `{key}` | Row “{row}” must have the form {form}, with two numbers | Zeile „{row}“ muss die Form {form} mit zwei Zahlen haben | new; `form` is `range:cycles` for `spectrum` and `r_e:r_t` for `pairs`, passed by the caller |
| 666 | `bad first value in {row:?}` | `series.row-form` | `{key}` | Row “{row}” must have the form {form}, with two numbers | Zeile „{row}“ muss die Form {form} mit zwei Zahlen haben | new |
| 666 | `bad second value in {row:?}` | `series.row-form` | `{key}` | Row “{row}” must have the form {form}, with two numbers | Zeile „{row}“ muss die Form {form} mit zwei Zahlen haben | new |
| 781 | `no accidental action (class A)` | `value.action-class` | `actions` | The accidental combination needs an accidental action (class A) | Die außergewöhnliche Kombination braucht eine außergewöhnliche Einwirkung (Klasse A) | new |
| 792 | `no seismic action (class E)` | `value.action-class` | `actions` | The seismic combination needs a seismic action (class E) | Die Erdbebenkombination braucht eine Erdbebeneinwirkung (Klasse E) | new |
| 847 | `category {category} belongs to Table {}, not Annex {prefix}` | `value.category-annex` | `category` | The action category “{category}” belongs to Table {table}, not to Annex {prefix} | Die Einwirkungskategorie „{category}“ gehört zu Tabelle {table}, nicht zu Anhang {prefix} | new; `table` is `entry.table` |
| 960 | `missing inputs: acc_v, acc_h, deck_acc, twist or deflection` | `input.missing-any` | `acc_v`, `acc_h`, `deck_acc`, `twist`, `deflection` | Enter at least one of these: {label} | Mindestens eine dieser Eingaben angeben: {label} | `Refusal::missing_any(&["acc_v", "acc_h", "deck_acc", "twist", "deflection"])` |
| 1000 | `{mean} must be finite` | `input.not-finite` | `{mean}` | “{label}” must be a finite number | „{label}“ muss eine endliche Zahl sein | new |
| 1010, 1048 | `FORM did not converge in {} iterations (indeterminate, no verdict)` | `form.not-converged` | `r_mean`, `r_sd`, `e_mean`, `e_sd` | The reliability analysis finds no design point within {iterations} iterations; check the mean values and standard deviations | Die Zuverlässigkeitsanalyse findet in {iterations} Iterationen keinen Bemessungspunkt; Mittelwerte und Standardabweichungen prüfen | new; with a second action also `e2_mean` and `e2_sd`; no single input is wrong, all of them decide the result; `iterations` is `form.iterations` |
| 1101 | `input n must be a whole number` | `input.whole-number` | `n` | “{label}” must be a whole number | „{label}“ muss eine ganze Zahl sein | new |
| 1104, 1129 | `input n must be at least 1` | `input.out-of-range` | `n` | “{label}” must be at least 1 | „{label}“ muss mindestens 1 sein | `Refusal::out_of_range("n", 1.0..)`; limit from the first column of Table D1 (`FRACTILE_NODES[0].1`) |
| 1111 | `n must be at least 1 (V known) or 3 (V unknown)` | `value.test-count` | `n` | Without a known coefficient of variation, Table D1 needs at least 3 tests | Ohne bekannten Variationskoeffizienten braucht Tabelle D1 mindestens 3 Versuche | new; the limit 3 is typed in `k_n`; give it a constant and use it here |

### By hand: calls of the helpers `not_offered` and `not_among`

These lines hold no literal of their own, so the script cannot place them.

| Line | Input | Replace by |
|---|---|---|
| 65 | every picker | `Refusal::not_offered(key, value)` |
| 80, 526, 548, 746, 490 | `structure`, `g_value_basis`, `q_value_basis`, `set`, the five of E90.07 | `Refusal::not_offered(key, other)`; the picker check above refuses first |
| 374 | `use` | new `value.use`: EN "The use “{other}” does not exist; enter building, crane_runway, silo, tower, bridge, footbridge or railway" / DE „Die Nutzung „{other}“ gibt es nicht; building (Gebäude), crane_runway (Kranbahn), silo, tower (Turm), bridge (Brücke), footbridge (Fußgängerbrücke) oder railway (Eisenbahnbrücke) eingeben“ |
| 474 | `situations` | new `value.situation`: EN "The design situation “{other}” does not exist; enter persistent, transient, accidental, seismic or fatigue" / DE „Die Bemessungssituation „{other}“ gibt es nicht; persistent (ständig), transient (vorübergehend), accidental (außergewöhnlich), seismic (Erdbeben) oder fatigue (Ermüdung) eingeben“ |
| 582 | `material` | new `value.material`: EN "There is no partial factor for the material “{material}”; enter concrete, steel or timber, or other with a partial factor of your own" / DE „Für den Werkstoff „{material}“ gibt es keinen Teilsicherheitsbeiwert; concrete (Beton), steel (Stahl) oder timber (Holz) eingeben oder other (anderer) mit eigenem Beiwert“ |
| 602 | `analysis` | new `value.analysis`: EN "The type of analysis “{analysis}” does not exist; enter first-order, second-order, plastic or non-linear" / DE „Die Berechnungsart „{analysis}“ gibt es nicht; first-order (Theorie I. Ordnung), second-order (Theorie II. Ordnung), plastic (plastisch) oder non-linear (nichtlinear) eingeben“ |

The four text inputs would be better as pickers in the vocabulary; then `not_offered` fits and the words come from one source.

## `💡️inferences/⚖️checks/📈️reliability-math/🦀️.rs`

Used by design cases and document analyses. "none" under fields: only the document analyses reach the line, and their row already targets the field.

| Line | Today | code | fields | EN | DE | Call |
|---|---|---|---|---|---|---|
| 34 | `{kind}: mean and a positive standard deviation are required` | `value.distribution-moments` | none | A distribution needs a finite mean value and a standard deviation greater than 0 | Eine Verteilung braucht einen endlichen Mittelwert und eine Standardabweichung größer als 0 | new; document analyses only; the design case names mean or standard deviation before |
| 41 | `mean must be a positive finite number` | `value.distribution-moments` | none | This distribution needs a mean value greater than 0 | Diese Verteilung braucht einen Mittelwert größer als 0 | new; document analyses only |
| 42 | `unknown distribution {other}` | `value.distribution` | none | The distribution “{other}” does not exist; choose normal, lognormal, Gumbel or Weibull | Die Verteilung „{other}“ gibt es nicht; Normal-, Lognormal-, Gumbel- oder Weibull-Verteilung wählen | new; document analyses only |
| 336 | `the standard evaluation needs at least 3 positive (r_e, r_t) pairs, V_rt ≥ 0 and a positive g_rt(X_m)` | `series.test-pairs` | `pairs` | The standard evaluation needs at least 3 pairs r_e:r_t with values greater than 0 | Die Standardauswertung braucht mindestens 3 Paare r_e:r_t mit Werten größer als 0 | new; split the condition: V_rt below 0 is `out_of_range("v_rt", 0.0..)`, g_rt(X_m) not above 0 is `out_of_range("g_rt_mean", (Bound::Excluded(0.0), Bound::Unbounded))`; the design case checks both before |
| 344 | `Table D1 has no k_n for n = {n} with V_X unknown` | `value.test-count` | `pairs` | Table D1 has no factor k_n for {n} tests with an unknown coefficient of variation | Tabelle D1 enthält keinen Beiwert k_n für {n} Versuche bei unbekanntem Variationskoeffizienten | new |
| 345 | `Table D1 has no k_n for n = ∞ with V_X unknown` | `value.test-count` | `pairs` | Table D1 has no limit value of the factor k_n | Tabelle D1 enthält keinen Grenzwert des Beiwerts k_n | new; cannot happen while the registry holds the row |
| 355 | `spectrum bin (Δσ = {range}, n = {cycles}, Δσ_C = {category}) needs finite non-negative Δσ and n and a positive Δσ_C` | `series.spectrum-bin` | none | Every spectrum bin needs a stress range and a number of cycles of at least 0 and a detail category greater than 0 | Jede Kollektivklasse braucht eine Spannungsschwingbreite und eine Lastspielzahl von mindestens 0 und einen Kerbfall größer als 0 | new; document analyses only; the row names the bin |
| 407 | `FORM did not converge in 100 iterations` | `form.not-converged` | none | The reliability analysis finds no design point within 100 iterations; check the mean values and standard deviations | Die Zuverlässigkeitsanalyse findet in 100 Iterationen keinen Bemessungspunkt; Mittelwerte und Standardabweichungen prüfen | new; document analyses only; take the number from `form.iterations` |
| 415 | `FORM did not converge in {} iterations` | `form.not-converged` | none | The reliability analysis finds no design point within {iterations} iterations; check the mean values and standard deviations | Die Zuverlässigkeitsanalyse findet in {iterations} Iterationen keinen Bemessungspunkt; Mittelwerte und Standardabweichungen prüfen | new; document analyses only; `iterations` is `form.iterations` |
| 461 | `test statistics need a positive mean, a non-negative standard deviation and V_X and a positive η_d` | `value.test-statistics` | none | The test evaluation needs a mean value and a conversion factor η_d greater than 0, and a standard deviation and a coefficient of variation of at least 0 | Die Versuchsauswertung braucht einen Mittelwert und einen Umrechnungsfaktor η_d größer als 0 sowie eine Standardabweichung und einen Variationskoeffizienten von mindestens 0 | new; document analyses only |
| 464 | `Table D1 has no k_n for n = {sample_size} with V_X {}` | `value.test-count` | none | Table D1 has no factor k_n for {sample_size} tests; without a known coefficient of variation at least 3 are needed | Tabelle D1 enthält keinen Beiwert k_n für {sample_size} Versuche; ohne bekannten Variationskoeffizienten sind mindestens 3 nötig | new; document analyses only; the inner literals "known" and "unknown" go |
| 472 | `unknown test distribution {other}` | `value.distribution` | none | The distribution “{other}” does not exist; choose normal or lognormal | Die Verteilung „{other}“ gibt es nicht; Normal- oder Lognormalverteilung wählen | new; document analyses only |

## `💡️inferences/⚖️checks/🧮️combination-generator/🦀️.rs`

| Line | Today | code | fields | EN | DE | Call |
|---|---|---|---|---|---|---|
| 96 | `action row {row:?} needs id\|class\|value` | `series.action-row` | `actions` | Row “{row}” of the actions must have the form id\|class\|value, with the class G, P, Q, A or E and a number as value | Zeile „{row}“ der Einwirkungen muss die Form id\|class\|value haben, mit der Klasse G, P, Q, A oder E und einer Zahl als Wert | new |
| 98 | `unknown action class {:?} in {row:?}` | `series.action-row` | `actions` | Row “{row}” of the actions must have the form id\|class\|value, with the class G, P, Q, A or E and a number as value | Zeile „{row}“ der Einwirkungen muss die Form id\|class\|value haben, mit der Klasse G, P, Q, A oder E und einer Zahl als Wert | new |
| 99 | `bad action value {:?} in {row:?}` | `series.action-row` | `actions` | Row “{row}” of the actions must have the form id\|class\|value, with the class G, P, Q, A or E and a number as value | Zeile „{row}“ der Einwirkungen muss die Form id\|class\|value haben, mit der Klasse G, P, Q, A oder E und einer Zahl als Wert | new |
| 261 | `variable action {} has unknown ψ category {:?}` | `value.psi-category` | `actions` | The variable action “{id}” has the category “{category}”, which is not in the ψ tables | Die veränderliche Einwirkung „{id}“ hat die Kategorie „{category}“, die nicht in den ψ-Tabellen steht | new; `id` is `action.id`, `category` is `action.category` |

## `💡️inferences/📊️annex-analyses/🦀️.rs`

| Line | Today | code | fields | EN | DE | Call |
|---|---|---|---|---|---|---|
| 344 | `pair {row} needs r_e:r_t` | `series.row-form` | `pairs` | Test pair “{row}” must have the form r_e:r_t, with two numbers | Versuchspaar „{row}“ muss die Form r_e:r_t mit zwei Zahlen haben | new; the two `map_err(\|e\| e.to_string())` on the next line show the English error of the number parser; give them the same refusal |

## The nine general sentences

| Sentence | EN | DE | Constructor |
|---|---|---|---|
| unknown value | Input {key} has the unknown value {value} | Eingabe {key} hat den unbekannten Wert {value} | `not_offered`; for text inputs without choices `new` with the admissible words |
| row form | Input {key}: row {row} needs the form {form} | Eingabe {key}: Zeile {row} braucht die Form {form} | none fits; a constructor `row_form(key, row, form)` would serve every norm with list inputs |
| order | Input {a} must not exceed input {b} | Eingabe {a} darf Eingabe {b} nicht überschreiten | `inconsistent`, which does not say which one is too large; `new` says it |
| not zero | Input {key} must not be 0 | Eingabe {key} darf nicht 0 sein | none fits; `new` |
| open range | Input {key} must lie between {lo} and {hi}, both excluded | Eingabe {key} muss zwischen {lo} und {hi} liegen, beide ausgeschlossen | `out_of_range` with `Bound::Excluded` |
| at least | Input {key} must be at least {lo} | Eingabe {key} muss mindestens {lo} sein | `out_of_range(key, lo..)` |
| action class | Input {key} needs an action of class {class} | Eingabe {key} braucht eine Einwirkung der Klasse {class} | `new`, only in EN 1990 |
| positive rows | Input {key} needs at least {n} rows of positive numbers | Eingabe {key} braucht mindestens {n} Zeilen mit positiven Zahlen | `new`; together with the row form |
| other table | Input {key}: {value} belongs to Table {table}, not Annex {annex} | Eingabe {key}: {value} gehört zu Tabelle {table}, nicht zu Anhang {annex} | `new`, only in EN 1990 |

## Refused in live since 23 December, with a sentence of the old table

| Entry | Condition | Sentence for the typed refusal |
|---|---|---|
| E90.15, E90.16, E90.19, E90.26 (`lasting_actions`, line 116) | the list holds only accidental or seismic actions | `value.action-class`, `actions`, EN "This combination needs a permanent, prestressing or variable action (class G, P or Q)" / DE „Diese Kombination braucht eine ständige, eine Vorspann- oder eine veränderliche Einwirkung (Klasse G, P oder Q)“; it shares the literal `missing input actions` with the empty list, so set it by hand |
| E90.23 (line 818) | the category is not in the ψ tables | `value.psi-category`, as in E90.09; placed by the script |

## Already in live (before the decision of 23 December)

The sites that the old table could express were rewritten in live before this decision, and two results changed with it: a class such as `rc` = 2.9 is refused instead of cut to 2, and an action list without a row is refused instead of giving E_d = 0. The test `every_refusal_names_the_input_to_correct_in_english_and_german` with `📇️catalogue/refusals.json` (37 cases) compares the sentences of today; with the typed refusal it has to compare `code` and `fields` instead.
