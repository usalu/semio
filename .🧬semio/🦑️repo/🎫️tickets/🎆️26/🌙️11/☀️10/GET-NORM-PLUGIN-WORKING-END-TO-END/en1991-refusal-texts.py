#!/usr/bin/env python3
"""Writes en1991-refusal-texts.json and refusals-en1991.md from the drafts below; checks every literal, field and sentence against the code and the input vocabulary. Usage: en1991-refusal-texts.py [--write]"""
import json, pathlib, re, sys
T = pathlib.Path(__file__).resolve().parent
R = next(p for p in T.parents if (p / 'CLAUDE.md').exists())
S = next(R.glob('✏*s/🔌*plugins/📕*norm/🗿*artifacts/🏋*en1991/🏅*standards/🔖*1/🪆*subsets/✳*any/🧬*schema'))
C = next(S.glob('💡*inferences/⚖*checks/📇*catalogue'))
B = next(C.glob('🌉*structures'))
one = lambda base, glob: next(base.glob(glob))
FILES = {'root': one(C, '🦀*.rs'), 'gravity': one(C, '🧱*/🦀*.rs'), 'fire': one(C, '🔥*/🦀*.rs'), 'snow': one(C, '❄*/🦀*.rs'), 'wind': one(C, '🌬*/🦀*.rs'), 'actions': one(C, '🌡*/🦀*.rs'), 'bridges': one(B, '🦀*.rs'), 'silo': one(B, '🌡*.rs'), 'crane': one(B, '🏗*.rs'), 'aero': one(B, '💨*.rs'), 'hslm': one(B, '🚄*.rs'), 'fatigue': one(B, '🚆*.rs'), 'tank': one(B, '🛢*.rs')}
ROWS = []

def row(file, old, code, keys, en, de, call='', hand=False, entries='', note='', kind=None):
    ROWS.append(dict(file=file, old=old, code=code, keys=keys.split() if isinstance(keys, str) else keys, en=en, de=de, call=call, hand=hand, entries=entries.split(), note=note, kind=kind))

def missing(file, old, key, entries='', hand=False):
    row(file, old, 'input.missing', key, 'The input “{label}” is missing', 'Die Eingabe „{label}“ fehlt', f'Refusal::missing({arg(key)})', hand, entries)

def arg(key):
    hole = re.fullmatch(r'\{(\w+)\}', key)
    return hole.group(1) if hole else f'&format!("{key}")' if '{' in key else f'"{key}"'

def above(file, old, key, entries='', hand=False, note=''):
    row(file, old, 'input.out-of-range', key, '“{label}” must be greater than 0{unit}', '„{label}“ muss größer als 0{unit} sein', f'Refusal::out_of_range({arg(key)}, (Bound::Excluded(0.0), Bound::Unbounded))', hand, entries, note)

def least0(file, old, key, entries='', hand=False, note=''):
    row(file, old, 'input.out-of-range', key, '“{label}” must be at least 0{unit}', '„{label}“ muss mindestens 0{unit} sein', f'Refusal::out_of_range({arg(key)}, 0.0..)', hand, entries, note)

def span(file, old, key, en, de, rng, entries='', note=''):
    row(file, old, 'input.out-of-range', key, '“{label}” must be ' + en, '„{label}“ muss ' + de + ' sein', f'Refusal::out_of_range({arg(key)}, {rng})', True, entries, note)

def offer(file, old, key, value, entries='', hand=False, note=''):
    row(file, old, 'input.not-offered', key, '“{%s}” is not offered for “{label}”{offers}' % value, '„{%s}“ wird für „{label}“ nicht angeboten{offers}' % value, f'Refusal::not_offered({arg(key)}, {value})', hand, entries, note)

def whole(file, old, key, entries='', hand=False):
    row(file, old, 'input.whole-number', key, '“{label}” must be a whole number', '„{label}“ muss eine ganze Zahl sein', f'Refusal::whole_number({arg(key)})', hand, entries)

def size(file, old, keys, entries='', hand=False, note=''):
    row(file, old, 'input.result-not-finite', keys, 'The result is not a finite number; check whether these values are too large or too small: {label}', 'Das Ergebnis ist keine endliche Zahl; prüfen, ob diese Werte zu groß oder zu klein sind: {label}', '', hand, entries, note)

BIND = 'the branch is `_` today: bind the value'
NAMED = 'name the range once and use it in the condition and here'

# root
missing('root', 'missing input {key}', '{key}')
row('root', 'input {key} must lie within 0 to 1', 'input.yes-no', '{key}', '“{label}” must be 1 (yes) or 0 (no)', '„{label}“ muss 1 (ja) oder 0 (nein) sein')
whole('root', 'input {key} must be a whole number', '{key}')
span('root', 'input {key} must lie within 0 to 255', '{key}', 'at least 0{unit} and at most 255{unit}', 'mindestens 0{unit} und höchstens 255{unit}', '0.0..=f64::from(u8::MAX)')
above('root', 'input {key} must be positive', '{key}', note='an infinite value or NaN is refused first, with `Refusal::not_finite(key)`')
row('root', 'unknown catalogue entry {entry_id}', 'catalogue.unknown-entry', '', 'The design check {entry_id} does not exist', 'Den Nachweis {entry_id} gibt es nicht', note='no entry, so no labels and no remedy; `evaluate_case` answers this case before with a row of its own')
# gravity
above('gravity', 'input gamma{suffix} must be positive', 'gamma{suffix}', 'E11.01')
row('gravity', 'unknown material {name}', 'en1991.density.no-value', ['material{suffix}', 'gamma{suffix}'], 'The table of the chosen annex has no unit weight for “{name}”; choose another material or enter the unit weight', 'Die Tabelle des gewählten Anhangs hat keine Wichte für „{name}“; einen anderen Werkstoff wählen oder die Wichte eingeben', entries='E11.01')
row('gravity', 'wall load {:.2} kN/m exceeds the equivalent-load range; apply the wall as an individual line load', 'en1991.partition.too-heavy', 'wall_load', 'The wall weighs {load} kN/m; only up to {limit} kN/m may it count as an area load, so enter it as a line load of its own', 'Die Wand wiegt {load_de} kN/m; nur bis {limit_de} kN/m darf sie als Flächenlast angesetzt werden, deshalb als eigene Linienlast eingeben', hand=True, entries='E11.02', note='fields: `wall_load` when it is entered, else `wall_gamma`, `wall_thickness`, `wall_height`, `finish`; limit: the last band `ndp.en1991.partition.band3.limit`, which the row already cites')
row('gravity', 'unknown category {cat}; admissible: {}', 'en1991.imposed.no-row', 'category', 'The load table of the chosen annex has no category {cat}; it has {known}', 'Die Lasttabelle des gewählten Anhangs hat keine Kategorie {cat}; sie hat {known}', hand=True, entries='E11.03', note='`let known = part_1_1::categories(c.annex).join(", ");`. Not `not_offered`: the picker offers the categories of both annexes, so its list would contain the refused one')
offer('gravity', 'unknown category {category}; admissible: {}', 'category', 'category', 'E11.04 E11.05', True)
whole('gravity', 'input storeys must be a whole number from 1 to 255', 'storeys', 'E11.04', True)
span('gravity', 'input storeys must be a whole number from 1 to 255', 'storeys', 'at least 1{unit} and at most 255{unit}', 'mindestens 1{unit} und höchstens 255{unit}', '1.0..=f64::from(u8::MAX)', 'E11.04')
row('gravity', 'no barrier line load for category {cat}', 'en1991.barrier.no-load', 'category', 'There is no barrier load for category {cat}; it exists for the categories A to E', 'Für die Kategorie {cat} gibt es keine Geländerlast; es gibt sie für die Kategorien A bis E', entries='E11.05')
row('gravity', 'category H missing', 'en1991.imposed.no-category-h', '', 'The table of imposed loads has no row for category H', 'Die Tabelle der Nutzlasten hat keine Zeile für die Kategorie H', entries='E11.06', note='not reachable: both annexes have the row, and the entry has no input to name')
offer('gravity', 'forklift class must be 1 to 6', 'class', 'class', 'E11.07')
offer('gravity', 'unknown tyres {other}; admissible: pneumatic, solid', 'tyres', 'other', 'E11.07')
# fire
least0('fire', 'input t_min must not be negative', 't_min', 'E12.01')
offer('fire', 'unknown curve {other}; admissible: standard, external, hydrocarbon', 'curve', 'other', 'E12.01')
offer('fire', 'curve needs compartment data', 'curve', 'curve', 'E12.01', True, 'not reachable: the three curves above need no compartment; pass `c.s("curve")?`')
row('fire', 'The German National Annex uses Annex AA for a fully developed compartment fire', 'annex.german-fire-compartment', '', 'In Germany, a fully developed compartment fire is calculated by Annex AA of the National Annex, not by this curve', 'In Deutschland wird ein vollentwickelter Brand im Brandabschnitt nach Anhang AA des Nationalen Anhangs berechnet, nicht mit dieser Kurve', entries='E12.02', kind='notApplicable')
span('fire', 'input b must lie within {b_min} to {b_max} J/m²s^½K', 'b', 'at least 100{unit} and at most 2200{unit}', 'mindestens 100{unit} und höchstens 2200{unit}', 'b_min..=b_max', 'E12.02', 'limits from the registry')
offer('fire', 'input water_supplies must be 0, 1 or 2', 'water_supplies', 'other', 'E12.03', True, BIND)
above('fire', 'input q_fk_mj must be positive', 'q_fk_mj', 'E12.03')
offer('fire', 'unknown occupancy {occ}; admissible: {}', 'occupancy', 'occ', 'E12.03', True)
offer('fire', 'unknown occupancy', 'occupancy', 'occupancy', 'E12.03', True, 'pass the text read just before')
offer('fire', 'No typical-use row in Table BB.1 for {occupancy}', 'occupancy', 'occupancy', 'E12.03')
span('fire', 'BB.3.2 requires combustion efficiency at most 1 and nonnegative construction fire load', 'bb_use_chi', 'greater than 0{unit} and at most 1{unit}', 'größer als 0{unit} und höchstens 1{unit}', '(Bound::Excluded(0.0), Bound::Included(1.0))', 'E12.03')
least0('fire', 'BB.3.2 requires combustion efficiency at most 1 and nonnegative construction fire load', 'bb_construction_mj', 'E12.03', True)
least0('fire', 'BB.2 requires a nonnegative effective surveyed fire load', 'bb_survey_mj', 'E12.03')
offer('fire', 'unknown fire load basis {source}', 'bb_source', 'source', 'E12.03')
row('fire', 'Use the German annex for the Annex BB.5 reliability method', 'annex.german-reliability', '', 'This method exists only in the German National Annex (Annex BB.5)', 'Dieses Verfahren gibt es nur im deutschen Nationalen Anhang (Anhang BB.5)', entries='E12.03.1', kind='notApplicable')
offer('fire', 'Select an occupancy covered by Table BB.3', 'bb_ignition_use', 'occupancy', 'E12.03.1')
offer('fire', 'Select a supported Table BB.3 probability method', 'bb_probability_method', 'other', 'E12.03.1', True, BIND)
span('fire', 'The occupant response failure probability must lie within (0, 1]', 'bb_occupant_failure', 'greater than 0{unit} and at most 1{unit}', 'größer als 0{unit} und höchstens 1{unit}', '(Bound::Excluded(0.0), Bound::Included(1.0))', 'E12.03.1')
BRIGADE = 'Supply an applicable brigade response time or a substantiated project failure probability'
offer('fire', BRIGADE, 'bb_brigade', 'service', 'E12.03.1', True, 'for an unknown service; `match service` in the closure')
above('fire', BRIGADE, 'bb_response_min', 'E12.03.1', True, 'for `public`')
span('fire', BRIGADE, 'bb_response_min', 'greater than 0{unit} and less than 10{unit}', 'größer als 0{unit} und kleiner als 10{unit}', '(Bound::Excluded(0.0), Bound::Excluded(ONSITE_RESPONSE_MIN))', 'E12.03.1', 'for `onsite_four` and `onsite_two`; the 10 min stand as a bare number in `brigade_failure`: make them a constant')
span('fire', BRIGADE, 'bb_brigade_project', 'greater than 0{unit} and at most 1{unit}', 'größer als 0{unit} und höchstens 1{unit}', '(Bound::Excluded(0.0), Bound::Included(1.0))', 'E12.03.1', 'for `project`')
offer('fire', 'Select a supported suppression system', 'bb_suppression', 'other', 'E12.03.1', True, 'pass the text of `bb_suppression`')
TARGET = 'Select the applicable Table BB.5 class or a substantiated project target probability'
offer('fire', TARGET, 'bb_failure_group', 'group', 'E12.03.1', True, 'for an unknown group; `match group` in the closure')
offer('fire', TARGET, 'bb_consequence', 'consequence', 'E12.03.1', True, 'for `office` and `other`')
row('fire', TARGET, 'en1991.fire.no-target', 'bb_consequence', 'Table BB.5 has no target for agricultural buildings with high consequences; choose medium or low consequences', 'Tabelle BB.5 hat keinen Zielwert für landwirtschaftliche Gebäude mit hohen Schadensfolgen; mittlere oder geringe Schadensfolgen wählen', hand=True, entries='E12.03.1', note='for `agricultural` with `high`; any other text there is `not_offered`')
span('fire', TARGET, 'bb_project_failure', 'greater than 0{unit} and less than 1{unit}', 'größer als 0{unit} und kleiner als 1{unit}', '(Bound::Excluded(0.0), Bound::Excluded(1.0))', 'E12.03.1', 'for `project`')
row('fire', 'The ratio of target to fire probability must permit a finite positive fire design factor', 'en1991.fire.no-factor', 'bb_failure_group bb_consequence area bb_ignition_use bb_occupant_failure bb_brigade bb_suppression', 'The method gives no partial factor for these values; the target failure probability must be below the probability of a damaging fire', 'Das Verfahren ergibt für diese Werte keinen Teilsicherheitsbeiwert; die Ziel-Versagenswahrscheinlichkeit muss unter der Wahrscheinlichkeit eines Schadenfeuers liegen', entries='E12.03.1', note='with `project`, `bb_project_failure` replaces `bb_consequence`')
row('fire', 'The German National Annex excludes Annex F for equivalent fire duration', 'annex.german-equivalent-duration', '', 'The German National Annex does not allow the equivalent fire duration of Annex F', 'Der deutsche Nationale Anhang lässt die äquivalente Branddauer nach Anhang F nicht zu', entries='E12.04', kind='notApplicable')
span('fire', 'input alpha_v must lie within 0.025 to 0.25', 'alpha_v', 'at least 0.025{unit} and at most 0.25{unit}', 'mindestens 0,025{unit} und höchstens 0,25{unit}', 'range', 'E12.04', NAMED)
row('fire', 'height z must lie above the virtual origin', 'en1991.fire.below-origin', 'z', 'The height z must lie above the virtual origin of the fire at {origin} m', 'Die Höhe z muss über dem virtuellen Ursprung des Brandes bei {origin_de} m liegen', hand=True, entries='E12.05', note='`origin` is `z0` with three decimals')
SERIES = 'times_min and temps_c must be strictly increasing series of equal length ≥ 2'
row('fire', SERIES, 'en1991.fire.series-unequal', 'times_min temps_c', 'Every time needs one temperature; there are {times} times and {temps} temperatures', 'Zu jeder Zeit gehört eine Temperatur; es sind {times} Zeiten und {temps} Temperaturen', hand=True, entries='E12.10', note='fields: only the shorter series')
row('fire', SERIES, 'en1991.fire.series-short', 'times_min temps_c', 'Enter at least two times with their temperatures', 'Mindestens zwei Zeiten mit ihren Temperaturen eingeben', hand=True, entries='E12.10')
row('fire', SERIES, 'en1991.fire.series-order', 'times_min', 'The times must increase from value to value', 'Die Zeiten müssen von Wert zu Wert zunehmen', hand=True, entries='E12.10')
# snow
offer('snow', 'unknown snow zone {zone}; admissible: {}', 'zone', 'zone', 'E13.01 E13.02 E13.09', True)
FACTORS = 'mu must not be negative and C_e, C_t must be positive'
least0('snow', FACTORS, 'mu', 'E13.01', True)
above('snow', FACTORS, 'c_e', 'E13.01', True)
above('snow', FACTORS, 'c_t', 'E13.01', True)
offer('snow', 'unknown CEN zone {other}; admissible: alpine, central_east, mediterranean', 'cen_zone', 'other', 'E13.02')
row('snow', 'exceptional snow load applies to the North German lowland only', 'annex.exceptional-snow-lowland', 'north_german_lowland', 'The site is entered as outside the North German lowland; the program knows no exceptional snow load of the German National Annex there (not verified against the printed annex)', 'Der Standort ist als außerhalb des Norddeutschen Tieflands eingegeben; dort kennt das Programm keine außergewöhnliche Schneelast des deutschen Nationalen Anhangs (nicht am gedruckten Anhang geprüft)', entries='E13.09', kind='notApplicable', note='decision of the coordinator, 23 December. Only for an entered 0; a missing input stays open through `Case::yes`. Ask for the lowland before `ground(c)?`, else a missing snow zone keeps the row open, and read `ndp.en1991.1-3.exceptional-factor` (NA.4, unverified) before it, so that the row cites it')
PERIOD = 'Annex D requires a snow return period of at least five years and a nonnegative coefficient of variation'
least0('snow', PERIOD, 'v', 'E13.10', True)
span('snow', PERIOD, 'n_years', 'at least 5{unit}', 'mindestens 5{unit}', '1.0 / part_1_3::return_period_probability_max()..', 'E13.10', 'limit from the registry')
offer('snow', 'unknown snow state {other}; admissible: fresh, settled_days, settled_months, wet', 'state', 'other', 'E13.11')
# wind
offer('wind', 'unknown terrain category {t}; admissible: 0, 1, 2, 3, 4', 'terrain', 't', 'E14.05')
offer('wind', 'unknown wind zone {z}; admissible: 1, 2, 3, 4', 'zone', 'z', 'E14.01')
offer('wind', 'unknown wind zone {zone}; admissible: 1, 2, 3, 4', 'zone', 'zone', 'E14.02')
YEAR = 'annual exceedance probability must lie within (0, 1)'
span('wind', YEAR, 'p', 'greater than 0{unit} and less than 1{unit}', 'größer als 0{unit} und kleiner als 1{unit}', '(Bound::Excluded(0.0), Bound::Excluded(1.0))', 'E14.06')
span('wind', YEAR, 'n_years', 'greater than 1{unit}', 'größer als 1{unit}', '(Bound::Excluded(1.0), Bound::Unbounded)', 'E14.06', 'when `p` is not entered and comes from the return period')
CPE = 'no c_pe table for zone {zone} and roof type {roof}'
row('wind', CPE, 'en1991.wind.no-zone', 'zone', 'The chosen roof type has no zone {zone} with external pressure coefficients', 'Die gewählte Dachform hat keinen Bereich {zone} mit Außendruckbeiwerten', hand=True, entries='E14.08', note='flat and duopitch roofs; the closure `missing` goes. The wall branch cannot fail for A to E and needs the same refusal only for the compiler')
row('wind', CPE, 'en1991.wind.no-roof-table', 'roof_type', 'For {shape} the program lacks the external pressure coefficients: {table} of EN 1991-1-4', 'Für den Außendruck {shape_de} fehlen dem Programm die Beiwerte: {table_de} der EN 1991-1-4', hand=True, entries='E14.08', kind='unconfirmed', note='shapes with a `RoofTableGap` (monopitch, hipped, cylindrical, unknown); all four texts are fields of the gap')
offer('wind', 'unknown mode {other}; admissible: framed, core, cantilever, lattice', 'mode', 'other', 'E14.15')
offer('wind', 'unknown structure {other}; admissible: concrete, steel, mixed', 'structure', 'other', 'E14.15')
row('wind', 'missing input b or c_fr and a_fr', 'input.missing-any', 'b rho c_fr a_fr', 'Enter the width and the air density for the Reynolds number, or the friction coefficient and the friction surface for the friction force', 'Breite und Luftdichte für die Reynolds-Zahl angeben oder Reibungsbeiwert und Reibungsfläche für die Reibungskraft', entries='E14.16')
# actions
offer('actions', 'unknown deck type {ty}; admissible: 1 steel, 2 composite, 3 concrete', 'deck_type', 'ty', 'E15.01')
offer('actions', 'unknown deck type', 'deck_type', 'ty', 'E15.01', note='not reachable: the line before refuses the same types')
offer('actions', 'unknown deck {other}; admissible: steel, composite, slab, box, beam', 'deck', 'other', 'E15.02')
offer('actions', 'unknown surfacing {other}; admissible: unsurfaced, waterproofed, 50mm, 100mm, 150mm, ballast', 'surfacing', 'other', 'E15.02')
offer('actions', 'unknown road {other}; admissible: motorway, urban, courtyard_cars, courtyard_lorries', 'road', 'other', 'E17.01')
row('actions', 'p_h, p_d_h and consequence must be non-empty series of equal length', 'en1991.risk.series-unequal', 'p_h p_d_h consequence', 'Every hazard needs a probability, a damage probability and a consequence; these lists are empty or shorter: {label}', 'Jede Gefährdung braucht Wahrscheinlichkeit, Schadenswahrscheinlichkeit und Folge; diese Listen sind leer oder kürzer: {label}', hand=True, entries='E17.07', note='fields: only the lists shorter than the longest; all three when all are empty')
# bridges
span('bridges', 'input width must lie within 0 to {}', 'width', 'greater than 0{unit} and at most 96{unit}', 'größer als 0{unit} und höchstens 96{unit}', '(Bound::Excluded(0.0), Bound::Included(part_2::WIDEST_CARRIAGEWAY_M))', 'E2.01 E2.02')
span('bridges', 'input axles must be positive', 'axles', 'at least 1{unit}', 'mindestens 1{unit}', '1.0..', 'E2.04')
offer('bridges', 'unknown load group {g}; admissible: {}', 'group', 'g', 'E2.09', True)
offer('bridges', 'input lane must be 1, 2 or 3', 'lane', 'lane', 'E2.10')
offer('bridges', 'unknown member {other}; admissible: deck, pier', 'member', 'other', 'E2.11')
offer('bridges', 'unknown direction {other}; admissible: vertical, horizontal, jogging', 'direction', 'other', 'E2.13')
row('bridges', 'classification factor alpha must be one of 0.75, 0.83, 0.91, 1.00, 1.10, 1.21, 1.33, 1.46', 'en1991.rail.classification-factor', 'alpha', 'The classification factor α must be one of these values: {known}', 'Der Klassifizierungsbeiwert α muss einer dieser Werte sein: {known_de}', hand=True, entries='E2.14', note='name the array of the condition and print it, in German with a decimal comma and semicolons between the values')
offer('bridges', 'unknown model {other}; admissible: sw0, sw2', 'model', 'other', 'E2.15')
above('bridges', 'loaded_length must be positive', 'loaded_length', 'E2.17')
offer('bridges', 'unknown hoist class {class}; admissible: HC1, HC2, HC3, HC4', 'hoist_class', 'class', 'E3.01')
offer('bridges', 'unknown hoist class {class}', 'hoist_class', 'class', 'E3.02')
CRANE = 'Crane loads must be nonnegative and the number of wheels must be a whole number'
least0('bridges', CRANE, 'q_c', 'E3.02', True)
least0('bridges', CRANE, 'q_h', 'E3.02', True)
whole('bridges', CRANE, 'wheels', 'E3.02', True)
row('bridges', 'missing inputs: give sum_q_r and runway_beams, or xi, m_drive and a, or skew_rad, or phi_7, v_1, m_c and s_b', 'input.missing-any', 'sum_q_r runway_beams xi m_drive a skew_rad phi_7 v_1 m_c s_b', 'Enter the values of at least one force: drive force (wheel loads and number of runway beams), transverse force (factor ξ, moment M and distance a), skewing (skew angle) or buffer force (factor φ₇, impact speed, crab mass and spring stiffness)', 'Die Werte mindestens einer Kraft eingeben: Antriebskraft (Radlasten und Anzahl der Kranbahnträger), Querkraft (Beiwert ξ, Moment M und Abstand a), Schräglauf (Schräglaufwinkel) oder Pufferkraft (Beiwert φ₇, Anprallgeschwindigkeit, Katzmasse und Federsteifigkeit)', entries='E3.03')
least0('bridges', 'input eccentricity must not be negative', 'eccentricity', 'E3.07')
size('bridges', 'F_s must be finite', 'mass eccentricity rpm', 'E3.07')
row('bridges', 'missing input capacity_t or hc and dc', 'input.missing-any', 'capacity_t hc dc', 'Enter the silo capacity, or the silo height and diameter', 'Siloinhalt angeben oder Silohöhe und Silodurchmesser', entries='E4.01')
least0('bridges', 'input z must not be negative', 'z', 'E4.03')
# silo, crane
least0('silo', 'input silo_delta_cooling must not be negative', 'silo_delta_cooling', 'E4.06')
span('silo', 'input silo_solid_poisson must lie within 0 to 0.5', 'silo_solid_poisson', 'at least 0{unit} and at most 0.5{unit}', 'mindestens 0{unit} und höchstens 0,5{unit}', 'range', 'E4.06', NAMED)
offer('silo', 'unknown model {source}', 'silo_modulus_source', 'source', 'E4.06')
size('silo', 'E_sU must be a positive finite number', 'silo_solid_weight silo_base_filling_stress', 'E4.06', note='the tested modulus is already checked, so only the estimate can fail')
size('silo', 'p_hT must be finite', 'silo_wall_expansion silo_delta_cooling silo_wall_thickness silo_wall_modulus', 'E4.06')
row('crane', 'input crane_duty must lie within 1 to 28', 'en1991.crane.no-duty', 'crane_duty', 'Table B.1 has no crane use {duty}', 'Tabelle B.1 hat keinen Kraneinsatz {duty}', entries='E3.06', note='not `not_offered`: it would print all 28 choices')
# rail aerodynamics
least0('aero', 'input {key} must not be negative', '{key}', '', note='becomes `Case::non_negative` and serves the six other places with this condition; an infinite value or NaN is refused first, with `Refusal::not_finite(key)`')
offer('aero', 'unknown model {train}', '{key}', 'train')
offer('aero', 'unknown model {panel}', 'rail_aero_small_panel', 'panel', 'E2.18 E2.18.3')
size('aero', 'q_k must be finite', '{sources}', '', True, '`pressures(pressure, sources: &[&str])`; `rail_aero_q`, for E2.18.1 and E2.18.2 also `rail_aero_q_other`')
row('aero', 'rail_aero_clearance_min must not exceed rail_aero_clearance_max', 'input.inconsistent', 'rail_aero_clearance_min rail_aero_clearance_max', 'The smallest distance must not be larger than the largest', 'Der kleinste Abstand darf nicht größer als der größte sein', entries='E2.18.3')
span('aero', 'input rail_aero_enclosed_length must lie within 0 to 20', 'rail_aero_enclosed_length', 'greater than 0{unit} and at most 20{unit}', 'größer als 0{unit} und höchstens 20{unit}', '(Bound::Excluded(0.0), Bound::Included(LONGEST_ENCLOSURE_M))', 'E2.18.4', NAMED)
offer('aero', 'unknown model {count}', 'rail_aero_enclosed_tracks', 'count', 'E2.18.4')
size('aero', 'q_2k must be finite', 'rail_aero_enclosed_overhead', 'E2.18.4')
# hslm
offer('hslm', 'unknown model {id}', 'rail_hslm_a_train', 'id', 'E2.22')
span('hslm', 'input rail_hslm_b_span must lie within 0 to 7', 'rail_hslm_b_span', 'greater than 0{unit} and at most 7{unit}', 'größer als 0{unit} und höchstens 7{unit}', '(Bound::Excluded(0.0), Bound::Included(LONGEST_SPAN_M))', 'E2.22.1', NAMED)
span('hslm', 'input rail_hslm_b_count must lie within 10 to 20', 'rail_hslm_b_count', 'at least 10{unit} and at most 20{unit}', 'mindestens 10{unit} und höchstens 20{unit}', 'counts', 'E2.22.1', NAMED)
whole('hslm', 'input rail_hslm_b_count must be a whole number', 'rail_hslm_b_count', 'E2.22.1')
span('hslm', 'input rail_hslm_b_spacing must lie within 2.5 to 3.5', 'rail_hslm_b_spacing', 'at least 2.5{unit} and at most 3.5{unit}', 'mindestens 2,5{unit} und höchstens 3,5{unit}', 'spacings', 'E2.22.1', NAMED)
row('hslm', 'inputs rail_hslm_b_count and rail_hslm_b_spacing must match Figure 6.14', 'en1991.rail.figure-6-14', 'rail_hslm_b_count rail_hslm_b_spacing', 'For this span, Figure 6.14 gives {n} axles at a spacing of {d} m; enter these values or leave both inputs empty', 'Für diese Stützweite gibt Bild 6.14 {n} Achsen im Abstand von {d_de} m an; diese Werte eingeben oder beide Eingaben leer lassen', hand=True, entries='E2.22.1', note='fields: only the value that differs')
row('hslm', 'missing inputs: rail_hslm_b_count, rail_hslm_b_spacing (Figure 6.14)', 'input.missing', 'rail_hslm_b_count rail_hslm_b_spacing', 'Read the number of axles and their spacing for this span from Figure 6.14 and enter both', 'Anzahl und Abstand der Achsen für diese Stützweite aus Bild 6.14 ablesen und beide eingeben', entries='E2.22.1')
offer('hslm', 'unknown structure {shape}', 'rail_hslm_structure', 'shape', 'E2.22.2')
# fatigue
span('fatigue', 'input rail_fatigue_speed must lie within 0 to 200', 'rail_fatigue_speed', 'greater than 0{unit} and at most 200{unit}', 'größer als 0{unit} und höchstens 200{unit}', '(Bound::Excluded(0.0), Bound::Included(HIGHEST_SPEED_KMH))', 'E2.21.1', NAMED)
least0('fatigue', 'input rail_fatigue_stress must not be negative', 'rail_fatigue_stress', 'E2.21')
size('fatigue', 'Δσ_C / γ_Mf must be a positive finite number', 'rail_fatigue_strength rail_fatigue_gamma_m', 'E2.21')
size('fatigue', 'γ_Ff·λ·Φ₂·Δσ_71 / (Δσ_C/γ_Mf) must be finite', 'rail_fatigue_gamma_f rail_fatigue_lambda rail_fatigue_stress rail_fatigue_strength rail_fatigue_gamma_m', 'E2.21')
offer('fatigue', 'input rail_fatigue_mix must be standard, heavy or light', 'rail_fatigue_mix', 'other', 'E2.21.3', True, BIND)
# tank
offer('tank', 'unknown structure {enclosure}', 'tank_wind_enclosure', 'enclosure', 'E4.09')
least0('tank', 'input {key} must not be negative', '{key}', note='`Case::non_negative`')
size('tank', 'w_net must be finite', 'tank_wind_cpe tank_wind_qe tank_wind_qi', 'E4.09', note='an infinite `tank_wind_cpe` itself: `Refusal::not_finite("tank_wind_cpe")`')
offer('tank', 'unknown situation {situation}', 'tank_pressure_situation', 'situation', 'E4.09.1')
size('tank', 'p_max − p_min must be finite', 'tank_pressure_min tank_pressure_max', 'E4.09.1', note='an infinite pressure itself: `Refusal::not_finite` with its key')
row('tank', 'tank_pressure_min must not exceed tank_pressure_max', 'input.inconsistent', 'tank_pressure_min tank_pressure_max', 'The minimum pressure must not be higher than the maximum pressure', 'Der minimale Druck darf nicht höher als der maximale sein', entries='E4.09.1')

# check
CALL = re.compile(r'(?:Err\((?:format!\()?|ok_or\(|ok_or_else\(\|\| (?:format!\()?|missing = \|\| format!\()"((?:[^"\\]|\\.)*)"')
found, faults, shown = {}, [], []
for name, path in FILES.items():
    for number, text in enumerate(path.read_text().split('\n'), 1):
        for hit in CALL.finditer(text):
            if hit.group(1) != '{} (EN 1991-1-4, {})': found.setdefault((name, hit.group(1)), []).append(number)
drafted = {(r['file'], r['old']) for r in ROWS}
faults += [f'no draft: {k} {found[k]}' for k in found if k not in drafted] + [f'not in the code: {k}' for k in drafted if k not in found]
vocabulary = json.loads(one(C, '📚*/🔣*.json').read_text())['inputs']
declared = {}
for path in FILES.values():
    for m in re.finditer(r'Entry \{ id: "([^"]+)".*?inputs: &\[([^\]]*)\]', path.read_text()): declared[m.group(1)] = re.findall(r'"([^"]+)"', m.group(2))
def spec(entry, key):
    rows = [v for v in vocabulary if v['key'] == key]
    return next((v for v in rows if entry in v.get('scope', '').split(',')), next((v for v in rows if not v.get('scope')), None))
SAMPLE = dict(name='peat', load='7.00', load_de='7,00', limit='5', limit_de='5', known='A, B, C1', known_de='0,75; 0,83; 1,00', cat='F', category='X', origin='1.250', origin_de='1,250', times='5', temps='4', zone='K', shape='a monopitch roof', shape_de='eines Pultdachs', table='Tables 7.3a and 7.3b', table_de='Tabellen 7.3a und 7.3b', n='10', d='3.5', d_de='3,5', duty='31', entry_id='E99.99')
for r in ROWS:
    r['lines'] = found.get((r['file'], r['old']), [0])
    for entry in r['entries'] or []:
        if entry not in declared: faults.append(f'no entry {entry}'); continue
        specs = []
        for key in (k.replace('{suffix}', '2') for k in r['keys']):
            if key not in declared[entry]: faults.append(f'{entry} does not declare {key}')
            specs.append(spec(entry, key))
        for lang in ('en', 'de'):
            labels = ', '.join(s[lang] for s in specs)
            offers = ', '.join(c[lang] for c in (specs[0].get('choices', []) if specs else []))
            unit = specs[0].get('unit') if specs else None
            t = r[lang].replace('{label}', labels).replace('{offers}', ('; ' + ('the choices are ' if lang == 'en' else 'zur Wahl stehen ') + offers) if offers else '').replace('{unit}', f' {unit}' if unit and unit != '1' else '')
            shown.append(f'{entry}: ' + re.sub(r'\{(\w+)[^}]*\}', lambda m: SAMPLE.get(m.group(1), 'xyz'), t) + '.')
suffix = lambda path: str(path.relative_to(C.parent))
print(f'{len(ROWS)} drafts, {len(found)} texts, {sum(map(len, found.values()))} places'); print('\n'.join(faults) or 'no faults')
if '--show' in sys.argv: print('\n'.join(shown))
if '--write' in sys.argv and not faults:
    out = []
    for r in ROWS:
        places = [{'file': suffix(FILES[r['file']]), 'line': line} for line in r['lines']]
        text = {'old': r['old'], 'code': r['code'], 'keys': r['keys'], 'en': r['en'], 'de': r['de']}
        item = {**text, 'sites': [], 'handSites': places} if r['hand'] else {**places[0], **text} if len(places) == 1 else {**text, 'sites': places}
        for name, value in (('kind', r['kind']), ('call', r['call']), ('entries', r['entries']), ('note', r['note'])):
            if value: item[name] = value
        out.append(item)
    (T / 'en1991-refusal-texts.json').write_text('[\n' + ',\n'.join(' ' + json.dumps(i, ensure_ascii=False) for i in out) + '\n]\n')
    cell = lambda text: text.replace('|', '\\|')
    md = (T / 'en1991-refusal-head.md').read_text().rstrip('\n').replace('DRAFTS', str(len(ROWS))).replace('TEXTS', str(len(found))).replace('PLACES', str(sum(map(len, found.values())))).replace('BYHAND', str(len({(r['file'], r['old']) for r in ROWS if r['hand']}))) + '\n'
    for name, path in FILES.items():
        md += f'\n## `{suffix(path)}`\n\n| Line | Today | code | fields | EN | DE | how |\n|---|---|---|---|---|---|---|\n'
        for r in (r for r in ROWS if r['file'] == name):
            how = '; '.join(x for x in ('by hand' if r['hand'] else 'script', {'notApplicable': '**not applicable**', 'unconfirmed': '**unconfirmed**'}.get(r['kind'], ''), f'`{r["call"]}`' if r['call'] else '', r['note']) if x)
            md += f'| {", ".join(map(str, r["lines"]))} | `{cell(r["old"])}` | `{r["code"]}` | {", ".join(f"`{k}`" for k in r["keys"]) or "none"} | {cell(r["en"])} | {cell(r["de"])} | {cell(how)} |\n'
    (T / 'refusals-en1991.md').write_text(md)
    print('written')
