//! 🚫️ Input gaps of the compliance checks: fields whose value makes a check uncomputable. The check then fails, names the field and never continues with an assumed value. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::{CheckBuilder, CheckStatus};

/// 🍰️ Largest deviation of the area shares of one layer from a sum of 1 (EN ISO 6946 §6.7.2: f_a + f_b + … = 1) that rounding of the shares explains.
pub const FRACTION_SUM_TOLERANCE: f64 = 0.005;

/// 🌉️ Largest size of Ψ [W/(m·K)] that is accepted as an entry, our own bound and no limit of a standard. A negative Ψ is possible, because outside dimensions count the heat loss of an outer corner twice: a wall of 14 cm insulation gives about -0.05, old masonry about -0.9, 80 cm of natural stone about -3.3.
pub const PSI_BOUND: f64 = 5.0;

/// 🌡️ Highest accepted interior temperature [°C]: above the boiling point the saturation pressure exceeds the air pressure, so a relative humidity has no meaning.
pub const T_INT_MAX_C: f64 = 100.0;

/// 🚫️ One field that keeps a check from being calculated, with the reason and the notice for the engineer.
#[derive(Clone)]
pub struct InputGap {
    subject: SubjectRef,
    explanation: LocalizedCopy,
    action: LocalizedCopy,
    status: CheckStatus,
}

impl InputGap {
    fn new(entity: &str, path: String, name: (&str, &str), found: &str, rule: (&str, &str)) -> Self {
        let ((en, de), (rule_en, rule_de)) = (name, rule);
        Self {
            subject: SubjectRef::new(entity, path, loc(en, de)),
            explanation: loc(
                &format!("{en}: {found}. The value must be {rule_en}, so this check cannot be calculated."),
                &format!("{de}: {found}. Der Wert muss {rule_de} sein, daher ist dieser Nachweis nicht berechenbar.", found = semio_s_plugin_norm_compliance::german_number(found)),
            ),
            action: loc(&format!("Enter a value {rule_en}: {en}."), &format!("Einen Wert eingeben, der {rule_de} ist: {de}.")),
            status: CheckStatus::Fail,
        }
    }

    fn beyond_the_model(element: &EnvelopeElement) -> Self {
        Self {
            subject: SubjectRef::new(
                &element.id,
                entity_field_path("elements", &element.id, "layers"),
                loc(&format!("Layers of element '{}'", element.id), &format!("Schichten des Bauteils '{}'", element.id)),
            ),
            explanation: loc(
                &format!("The segments of the layers give more than {SECTION_COMBINATION_LIMIT} section combinations. That is outside the range of our model, not a limit of the standard, so this check is not verified."),
                &format!("Die Abschnitte der Schichten ergeben mehr als {SECTION_COMBINATION_LIMIT} Schnittkombinationen. Das liegt außerhalb des Bereichs unseres Modells und ist keine Grenze der Norm, daher ist dieser Nachweis nicht geführt."),
            ),
            action: loc("Combine segments or layers, or verify the element with a numerical calculation (EN ISO 10211).", "Abschnitte oder Schichten zusammenfassen oder das Bauteil numerisch nachweisen (EN ISO 10211)."),
            status: CheckStatus::UnverifiedBasis,
        }
    }

    fn without_a_limit(entity: &str, path: String, name: (&str, &str), reason: (&str, &str), action: (&str, &str)) -> Self {
        Self {
            subject: SubjectRef::new(entity, path, loc(name.0, name.1)),
            explanation: loc(&format!("{} This check is not verified.", reason.0), &format!("{} Dieser Nachweis ist nicht geführt.", reason.1)),
            action: loc(action.0, action.1),
            status: CheckStatus::UnverifiedBasis,
        }
    }

    /// ❔️ Gives `check` the status, the reason and the advice of this gap and keeps the numbers it already carries.
    pub fn open(self, check: CheckBuilder) -> CheckBuilder {
        check.status(self.status).explanation(self.explanation).remedy(Remedy::advisory(self.subject, self.action))
    }

    /// 🚫️ The check `id` that reports this gap in place of a result: failed for an impossible entry, open beyond the range of the model.
    pub fn check(self, id: String, part: &str, clause: ClauseId, title: LocalizedCopy) -> CheckResult {
        CheckResult::assess(id, part, clause, self.subject.clone(), title)
            .status(self.status)
            .annex(AnnexChoice::De)
            .explanation(self.explanation)
            .remedy(Remedy::advisory(self.subject, self.action))
            .build()
    }
}

pub(super) fn positive_gap(entity: &str, path: String, name: (&str, &str), value: f64) -> Option<InputGap> {
    (!value.is_finite() || value <= 0.0).then(|| InputGap::new(entity, path, name, &value.to_string(), ("greater than 0", "größer als 0")))
}

fn non_negative_gap(entity: &str, path: String, name: (&str, &str), value: f64) -> Option<InputGap> {
    (!value.is_finite() || value < 0.0).then(|| InputGap::new(entity, path, name, &value.to_string(), ("at least 0", "mindestens 0")))
}

fn share_gap(entity: &str, path: String, name: (&str, &str), value: f64) -> Option<InputGap> {
    (!value.is_finite() || value <= 0.0 || value > 1.0).then(|| InputGap::new(entity, path, name, &value.to_string(), ("greater than 0 and at most 1", "größer als 0 und höchstens 1")))
}

fn range_gap(entity: &str, path: String, name: (&str, &str), value: f64, (low, high): (f64, f64)) -> Option<InputGap> {
    (!(low..=high).contains(&value)).then(|| InputGap::new(entity, path, name, &value.to_string(), (&format!("between {low} and {high}"), &format!("zwischen {low} und {high}"))))
}

fn inclination_range(entity: &str, path: String, name: (&str, &str), value: f64) -> Option<InputGap> {
    range_gap(entity, path, name, value, (0.0, 180.0))
}

fn azimuth_range(entity: &str, path: String, name: (&str, &str), value: f64) -> Option<InputGap> {
    range_gap(entity, path, name, value, (-360.0, 360.0))
}

type EntryRule = fn(&str, String, (&str, &str), f64) -> Option<InputGap>;

fn element_entry(element: &EnvelopeElement, field: &str, (en, de): (&str, &str), value: f64, rule: EntryRule) -> Option<InputGap> {
    rule(&element.id, entity_field_path("elements", &element.id, field), (&format!("{en} of element '{}'", element.id), &format!("{de} des Bauteils '{}'", element.id)), value)
}

fn layer_entry(element: &EnvelopeElement, layer: &LayerDocument, field: &str, (en, de): (&str, &str), value: f64, rule: EntryRule) -> Option<InputGap> {
    rule(&layer.id, layer_field_path(&element.id, &layer.id, field), (&format!("{en} of layer '{}'", layer.id), &format!("{de} der Schicht '{}'", layer.id)), value)
}

fn segment_entry(element: &EnvelopeElement, layer: &LayerDocument, segment: &LayerSegment, field: &str, (en, de): (&str, &str), value: f64, rule: EntryRule) -> Option<InputGap> {
    rule(&segment.id, segment_field_path(&element.id, &layer.id, &segment.id, field), (&format!("{en} of segment '{}'", segment.id), &format!("{de} des Abschnitts '{}'", segment.id)), value)
}

const THICKNESS: (&str, &str) = ("Thickness", "Dicke");
const LAMBDA: (&str, &str) = ("Thermal conductivity λ", "Wärmeleitfähigkeit λ");
const MU: (&str, &str) = ("Vapour resistance factor μ", "Wasserdampf-Diffusionswiderstandszahl μ");
const DENSITY: (&str, &str) = ("Density", "Rohdichte");
const SHARE: (&str, &str) = ("Area share", "Flächenanteil");
const INCLINATION: (&str, &str) = ("Inclination in °", "Neigung in °");

pub(super) fn is_window_or_door(element: &EnvelopeElement) -> bool {
    element.kind == "window" || element.kind == "door"
}

/// 🚪️ A door with a recorded layer stack: the document shows that it is opaque, so it is no window.
pub fn is_opaque_door(element: &EnvelopeElement) -> bool {
    element.kind == "door" && !element.layers.is_empty()
}

/// 🚪️ Why a check without a stack to compare does not apply: `fallback`, or for an opaque door the reference to its Table 3 result, which names the missing limit.
pub(super) fn no_comparison_reason(element: &EnvelopeElement, fallback: LocalizedCopy) -> LocalizedCopy {
    if is_opaque_door(element) {
        loc("Table 3 has no limit for opaque doors to compare with. The Table 3 result of this door names the missing limit.", "Tabelle 3 enthält für opake Türen keinen Grenzwert zum Vergleich. Das Ergebnis dieser Tür zu Tabelle 3 nennt den fehlenden Grenzwert.")
    } else {
        fallback
    }
}

/// ☀️ Whether solar gain through the element counts for S_vorh: a window, or a door that is not recorded as opaque.
pub fn admits_sun(element: &EnvelopeElement) -> bool {
    is_window_or_door(element) && !is_opaque_door(element)
}

pub(super) fn layer_lambda_gap(element: &EnvelopeElement, layer: &LayerDocument) -> Option<InputGap> {
    layer_entry(element, layer, "lambda", LAMBDA, layer.lambda, positive_gap)
}

pub(super) fn segment_lambda_gap(element: &EnvelopeElement, layer: &LayerDocument, segment: &LayerSegment) -> Option<InputGap> {
    segment_entry(element, layer, segment, "lambda", LAMBDA, segment.lambda, positive_gap)
}

fn layer_resistance_gap(element: &EnvelopeElement, layer: &LayerDocument) -> Option<InputGap> {
    let thickness = layer_entry(element, layer, "thicknessM", THICKNESS, layer.thickness_m, non_negative_gap);
    if thickness.is_some() {
        return thickness;
    }
    if layer.segments.is_empty() {
        return layer_lambda_gap(element, layer);
    }
    let segment = layer.segments.iter().find_map(|segment| {
        segment_entry(element, layer, segment, "fraction", SHARE, segment.fraction, non_negative_gap).or_else(|| if segment.fraction > 0.0 { segment_lambda_gap(element, layer, segment) } else { None })
    });
    let sum: f64 = layer.segments.iter().map(|segment| segment.fraction).sum();
    segment.or_else(|| {
        ((sum - 1.0).abs() > FRACTION_SUM_TOLERANCE).then(|| {
            InputGap::new(
                &layer.id,
                layer_field_path(&element.id, &layer.id, "segments"),
                (&format!("Sum of the area shares of layer '{}'", layer.id), &format!("Summe der Flächenanteile der Schicht '{}'", layer.id)),
                &format!("{sum:.3}"),
                ("equal to 1", "gleich 1"),
            )
        })
    })
}

/// 📐️ The inclination of an element outside 0° to 180°.
fn inclination_gap(element: &EnvelopeElement) -> Option<InputGap> {
    element_entry(element, "inclinationDeg", INCLINATION, element.inclination_deg, inclination_range)
}

/// 🧱️ The impossible inclination or first layer field of an opaque element that makes its thermal resistance uncomputable; a layer of thickness 0 or a segment of area share 0 is absent and contributes nothing.
pub fn resistance_gap(element: &EnvelopeElement) -> Option<InputGap> {
    if element.layers.is_empty() {
        return Some(InputGap::new(
            &element.id,
            entity_field_path("elements", &element.id, "layers"),
            (&format!("Number of layers of element '{}'", element.id), &format!("Anzahl der Schichten des Bauteils '{}'", element.id)),
            "0",
            ("greater than 0", "größer als 0"),
        ));
    }
    inclination_gap(element).or_else(|| element.layers.iter().find_map(|layer| layer_resistance_gap(element, layer))).or_else(|| section_combinations(&element.layers).is_none().then(|| InputGap::beyond_the_model(element)))
}

/// ⚖️ The entry that leaves the areal mass m′ of the Table 3 column unknown: a negative thickness, density or area share, else the missing entry when the stack has no mass; a single layer of density 0 next to layers with mass is an air layer.
pub fn mass_gap(element: &EnvelopeElement) -> Option<InputGap> {
    let negative = element.layers.iter().find_map(|layer| {
        layer_entry(element, layer, "thicknessM", THICKNESS, layer.thickness_m, non_negative_gap)
            .or_else(|| layer_entry(element, layer, "density", DENSITY, layer.density, non_negative_gap))
            .or_else(|| {
                layer.segments.iter().find_map(|segment| {
                    segment_entry(element, layer, segment, "fraction", SHARE, segment.fraction, non_negative_gap).or_else(|| segment_entry(element, layer, segment, "density", DENSITY, segment.density, non_negative_gap))
                })
            })
    });
    if negative.is_some() || part_2::surface_mass_kg_m2(&element.layers) > 0.0 {
        return negative;
    }
    let density = |layer: &LayerDocument| layer_entry(element, layer, "density", DENSITY, layer.density, positive_gap);
    let thickness = |layer: &LayerDocument| layer_entry(element, layer, "thicknessM", THICKNESS, layer.thickness_m, positive_gap);
    element.layers.iter().find_map(density).or_else(|| element.layers.iter().find_map(thickness))
}

/// 💧️ The first negative entry of the period balance; an entry of 0 is missing and stays with [`moisture_entries`].
pub fn moisture_gap(element: &EnvelopeElement) -> Option<InputGap> {
    element.layers.iter().find_map(|layer| {
        let thickness = layer_entry(element, layer, "thicknessM", THICKNESS, layer.thickness_m, non_negative_gap);
        if layer.segments.is_empty() {
            return thickness.or_else(|| layer_entry(element, layer, "lambda", LAMBDA, layer.lambda, non_negative_gap)).or_else(|| layer_entry(element, layer, "mu", MU, layer.mu, non_negative_gap));
        }
        thickness.or_else(|| {
            layer.segments.iter().find_map(|segment| {
                segment_entry(element, layer, segment, "fraction", SHARE, segment.fraction, non_negative_gap)
                    .or_else(|| segment_entry(element, layer, segment, "lambda", LAMBDA, segment.lambda, non_negative_gap))
                    .or_else(|| segment_entry(element, layer, segment, "mu", MU, segment.mu, non_negative_gap))
            })
        })
    })
}

/// 🌬️ A measured air change rate below 0.
pub fn airtightness_gap(n50: f64) -> Option<InputGap> {
    non_negative_gap("", "airtightnessN50".into(), ("Air change rate n50 in 1/h", "Luftwechselrate n50 in 1/h"), n50)
}

/// ➕️ The first negative ΔU correction of an element (EN ISO 6946 Annex F corrections only add heat loss).
pub fn delta_u_gap(element: &EnvelopeElement) -> Option<InputGap> {
    [("deltaUG", "ΔU_g", element.delta_u_g), ("deltaUF", "ΔU_f", element.delta_u_f), ("deltaUR", "ΔU_r", element.delta_u_r)].into_iter().find_map(|(field, symbol, value)| {
        non_negative_gap(
            &element.id,
            entity_field_path("elements", &element.id, field),
            (&format!("Correction {symbol} of element '{}'", element.id), &format!("Korrektur {symbol} des Bauteils '{}'", element.id)),
            value,
        )
    })
}

/// ℹ️ Names the ΔU corrections of 0 for a result that a forgotten correction could change; empty when all three are entered.
pub fn zero_correction_note(element: &EnvelopeElement) -> (String, String) {
    let zero = [("ΔU_g", element.delta_u_g), ("ΔU_f", element.delta_u_f), ("ΔU_r", element.delta_u_r)].into_iter().filter(|(_, value)| *value == 0.0).map(|(symbol, _)| symbol).collect::<Vec<_>>().join(", ");
    if zero.is_empty() {
        return (String::new(), String::new());
    }
    (
        format!(" Information: 0 counts as no correction for {zero}. If one was forgotten, this result can change."),
        format!(" Information: 0 gilt als keine Korrektur für {zero}. Wurde eine vergessen, kann sich dieses Ergebnis ändern."),
    )
}

/// 📐️ The missing area of an element.
pub fn area_gap(element: &EnvelopeElement) -> Option<InputGap> {
    positive_gap(
        &element.id,
        entity_field_path("elements", &element.id, "areaM2"),
        (&format!("Area of element '{}'", element.id), &format!("Fläche des Bauteils '{}'", element.id)),
        element.area_m2,
    )
}

/// 🌉️ The Ψ of a junction beyond [`PSI_BOUND`].
pub fn psi_gap(bridge: &ThermalBridge) -> Option<InputGap> {
    range_gap(
        &bridge.id,
        bridge_field_path(&bridge.id, "psi"),
        (&format!("Ψ of thermal bridge '{}' in W/(m·K)", bridge.id), &format!("Ψ der Wärmebrücke '{}' in W/(m·K)", bridge.id)),
        bridge.psi,
        (-PSI_BOUND, PSI_BOUND),
    )
}

/// 🌉️ The first recorded junction with an impossible Ψ or without a length: without one its loss Ψ·l would drop out of the sum unnoticed.
pub fn bridge_gap(bridges: &[ThermalBridge]) -> Option<InputGap> {
    bridges.iter().find_map(|bridge| {
        psi_gap(bridge).or_else(|| {
            positive_gap(
                &bridge.id,
                bridge_field_path(&bridge.id, "lengthM"),
                (&format!("Length of thermal bridge '{}'", bridge.id), &format!("Länge der Wärmebrücke '{}'", bridge.id)),
                bridge.length_m,
            )
        })
    })
}

/// 🔥️ The junction with the greatest heat gain when all junctions together take away at least the whole loss `loss_w_k` [W/K] of the envelope, which no building does; its Ψ must lie above the value that leaves a loss.
pub fn heat_gain_gap(bridges: &[ThermalBridge], loss_w_k: f64) -> Option<InputGap> {
    let sum = psi_l_sum(bridges);
    if loss_w_k + sum > 0.0 {
        return None;
    }
    let bridge = bridges.iter().min_by(|a, b| (a.psi * a.length_m).total_cmp(&(b.psi * b.length_m)))?;
    let least = (-(loss_w_k + sum - bridge.psi * bridge.length_m) / bridge.length_m * 1000.0).ceil() / 1000.0 + 0.0;
    Some(InputGap::new(
        &bridge.id,
        bridge_field_path(&bridge.id, "psi"),
        (&format!("Ψ of thermal bridge '{}' in W/(m·K)", bridge.id), &format!("Ψ der Wärmebrücke '{}' in W/(m·K)", bridge.id)),
        &bridge.psi.to_string(),
        (
            &format!("greater than {least} (otherwise the thermal bridges would take away the whole heat loss)"),
            &format!("größer als {} (sonst höben die Wärmebrücken den ganzen Wärmeverlust auf)", semio_s_plugin_norm_compliance::german_number(least)),
        ),
    ))
}

/// 📐️ The first opaque element with a negative area, else the opaque envelope area that is not positive although junctions refer to it.
pub fn envelope_area_gap(elements: &[EnvelopeElement]) -> Option<InputGap> {
    let negative = elements.iter().filter(|element| !is_window_or_door(element)).find_map(|element| element_entry(element, "areaM2", ("Area", "Fläche"), element.area_m2, non_negative_gap));
    negative.or_else(|| positive_gap("", "elements".into(), ("Opaque envelope area (sum of the element areas)", "Opake Hüllfläche (Summe der Bauteilflächen)"), opaque_envelope_area(elements)))
}

/// 🌡️ The room climate value from which no minimum temperature factor follows: θ_i not above θ_e or above [`T_INT_MAX_C`], or a relative humidity outside 0 to 1.
pub fn room_climate_gap(t_int_c: f64, rh_int: f64) -> Option<InputGap> {
    if !t_int_c.is_finite() || t_int_c <= MOULD_T_EXT_C || t_int_c > T_INT_MAX_C {
        return Some(InputGap::new(
            "",
            "tIntC".into(),
            ("Interior temperature θ_i in °C", "Raumlufttemperatur θ_i in °C"),
            &t_int_c.to_string(),
            (&format!("greater than {MOULD_T_EXT_C} and at most {T_INT_MAX_C}"), &format!("größer als {MOULD_T_EXT_C} und höchstens {T_INT_MAX_C}")),
        ));
    }
    share_gap("", "rhInt".into(), ("Interior relative humidity as a fraction", "Relative Raumluftfeuchte als Anteil"), rh_int)
}

/// ☀️ The first zone, window or opening field that would drop solar gain from S_vorh or leave it undefined.
pub fn solar_gain_gap(zone: &ThermalZone, openings: &[&EnvelopeElement]) -> Option<InputGap> {
    positive_gap(
        &zone.id,
        entity_field_path("zones", &zone.id, "floorAreaM2"),
        (&format!("Net floor area A_G of zone '{}'", zone.id), &format!("Nettogrundfläche A_G der Zone '{}'", zone.id)),
        zone.floor_area_m2,
    )
    .or_else(|| {
        zone.windows.iter().find_map(|window| {
            let entries: [(&str, &str, &str, f64, EntryRule); 4] = [
                ("areaM2", "Area", "Fläche", window.area_m2, positive_gap),
                ("gValue", "Solar energy transmittance g", "Gesamtenergiedurchlassgrad g", window.g_value, share_gap),
                ("shadingFc", "Shading factor F_c", "Abminderungsfaktor F_c", window.shading_fc, share_gap),
                ("inclinationDeg", INCLINATION.0, INCLINATION.1, window.inclination_deg, inclination_range),
            ];
            entries.into_iter().find_map(|(field, en, de, value, rule)| rule(&window.id, window_field_path(&zone.id, &window.id, field), (&format!("{en} of window '{}'", window.id), &format!("{de}, Fenster '{}'", window.id)), value))
        })
    })
    .or_else(|| {
        openings.iter().find_map(|element| area_gap(element).or_else(|| inclination_gap(element)).or_else(|| element_entry(element, "orientationDeg", ("Orientation in °", "Orientierung in °"), element.orientation_deg, azimuth_range)))
    })
    .or_else(|| {
        zone.windows.iter().find(|window| !WINDOW_ORIENTATIONS.contains(&window.orientation.as_str())).map(|window| {
            InputGap::without_a_limit(
                &window.id,
                window_field_path(&zone.id, &window.id, "orientation"),
                (&format!("Orientation of window '{}'", window.id), &format!("Orientierung, Fenster '{}'", window.id)),
                (
                    &format!("Orientation of window '{}': '{}' is none of the eight compass directions, so its share of the permissible value is unknown.", window.id, window.orientation),
                    &format!("Orientierung, Fenster '{}': '{}' ist keine der acht Himmelsrichtungen, der Anteil am zulässigen Wert ist daher unbekannt.", window.id, window.orientation),
                ),
                ("Select the orientation of the window.", "Orientierung des Fensters wählen."),
            )
        })
    })
}

/// 🧭️ The window orientations of Table 8.
pub const WINDOW_ORIENTATIONS: &[&str] = &["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// ☀️ The choice for which no permissible solar entry S_zul is recorded: the construction type, else the night ventilation of the zone.
pub fn summer_limit_gap(zone: &ThermalZone) -> InputGap {
    if !choices::HEAVINESS.iter().any(|choice| choice.value == zone.heaviness) {
        return InputGap::without_a_limit(
            &zone.id,
            entity_field_path("zones", &zone.id, "heaviness"),
            (&format!("Thermal heaviness of zone '{}'", zone.id), &format!("Bauweise der Zone '{}'", zone.id)),
            (
                &format!("Thermal heaviness of zone '{}': no permissible value S_zul is recorded for '{}'.", zone.id, zone.heaviness),
                &format!("Bauweise der Zone '{}': für '{}' ist kein zulässiger Wert S_zul hinterlegt.", zone.id, zone.heaviness),
            ),
            ("Select heavy, medium or light construction.", "Schwere, mittlere oder leichte Bauweise wählen."),
        );
    }
    let name = (format!("Night ventilation of zone '{}'", zone.id), format!("Nachtlüftung der Zone '{}'", zone.id));
    let night = choices::label(choices::NIGHT, &zone.night_ventilation);
    let reason = (format!("no permissible value S_zul is recorded for '{}'.", night.en), format!("für '{}' ist kein zulässiger Wert S_zul hinterlegt.", night.de));
    InputGap::without_a_limit(
        &zone.id,
        entity_field_path("zones", &zone.id, "nightVentilation"),
        (&name.0, &name.1),
        (&format!("{}: {}", name.0, reason.0), &format!("{}: {}", name.1, reason.1)),
        ("Select the night ventilation of the zone.", "Nachtlüftung der Zone wählen."),
    )
}

/// 🕳️ What an entry of 0 says about a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZeroMeaning {
    /// 🕳️ 0 is no possible value, so the entry is missing.
    Missing,
    /// ❔️ 0 is a possible value, so it may be meant or forgotten.
    MeantOrForgotten,
}

/// 🕳️ Gives `check` its explanation and, when `entries` is not empty, leaves it open: the text and one advisory remedy each name the fields, and no verdict rests on them. The caller passes no entries when the complete entries already prove the verdict.
pub fn keep_open(check: CheckBuilder, explanation: LocalizedCopy, entries: &[SubjectRef], meaning: ZeroMeaning) -> CheckBuilder {
    if entries.is_empty() {
        return check.explanation(explanation);
    }
    let names = entries.iter().map(|entry| entry.label.en.as_str()).collect::<Vec<_>>().join(", ");
    let names_de = entries.iter().map(|entry| entry.label.de.as_str()).collect::<Vec<_>>().join(", ");
    let (note, note_de) = match meaning {
        ZeroMeaning::Missing => (
            format!("Missing entry: {names}. Without it this check is neither passed nor failed."),
            format!("Fehlende Eingabe: {names_de}. Ohne sie ist dieser Nachweis weder erfüllt noch nicht erfüllt."),
        ),
        ZeroMeaning::MeantOrForgotten => (
            format!("Entry 0: {names}. Zero may be meant or forgotten, so this check is neither passed nor failed."),
            format!("Eingabe 0: {names_de}. Null kann gemeint oder vergessen sein, daher ist dieser Nachweis weder erfüllt noch nicht erfüllt."),
        ),
    };
    let check = check.status(CheckStatus::UnverifiedBasis).explanation(loc(&format!("{} {note}", explanation.en), &format!("{} {note_de}", explanation.de)));
    entries.iter().fold(check, |check, entry| {
        let action = loc(&format!("Enter or confirm the value: {}.", entry.label.en), &format!("Wert eingeben oder bestätigen: {}.", entry.label.de));
        check.remedy(Remedy::advisory(entry.clone(), action))
    })
}

/// 🌉️ The recorded junctions whose Ψ is 0: their loss Ψ·l is absent from the sum.
pub fn zero_psi_entries(bridges: &[ThermalBridge]) -> Vec<SubjectRef> {
    bridges
        .iter()
        .filter(|bridge| bridge.psi == 0.0)
        .map(|bridge| SubjectRef::new(&bridge.id, bridge_field_path(&bridge.id, "psi"), loc(&format!("Ψ of thermal bridge '{}'", bridge.id), &format!("Ψ der Wärmebrücke '{}'", bridge.id))))
        .collect()
}

fn is_entered(value: f64) -> bool {
    value.is_finite() && value > 0.0
}

/// 💧️ The layer and segment fields without which a section of the Annex A period balance is missing or cannot be calculated: thickness, λ, μ, and the area shares of a layer whose shares do not add up to 1.
pub fn moisture_entries(element: &EnvelopeElement) -> Vec<SubjectRef> {
    let mut entries = Vec::new();
    for layer in &element.layers {
        let mut need = |entered: bool, field: &str, en: &str, de: &str| {
            if !entered {
                entries.push(SubjectRef::new(&layer.id, layer_field_path(&element.id, &layer.id, field), loc(&format!("{en} of layer '{}'", layer.id), &format!("{de} der Schicht '{}'", layer.id))));
            }
        };
        need(is_entered(layer.thickness_m), "thicknessM", "Thickness", "Dicke");
        if layer.segments.is_empty() {
            need(is_entered(layer.lambda), "lambda", "Thermal conductivity λ", "Wärmeleitfähigkeit λ");
            need(is_entered(layer.mu), "mu", "Vapour resistance factor μ", "Wasserdampf-Diffusionswiderstandszahl μ");
            continue;
        }
        let sum: f64 = layer.segments.iter().map(|segment| segment.fraction).sum();
        let shares_complete = (sum - 1.0).abs() <= FRACTION_SUM_TOLERANCE;
        if !shares_complete && layer.segments.iter().all(|segment| is_entered(segment.fraction)) {
            need(false, "segments", "Area shares (sum not equal to 1)", "Flächenanteile (Summe ungleich 1)");
        }
        for segment in &layer.segments {
            let has_share = is_entered(segment.fraction);
            let absent = segment.fraction == 0.0 && shares_complete;
            for (field, en, de, entered) in [
                ("fraction", "Area share", "Flächenanteil", has_share || absent),
                ("lambda", "Thermal conductivity λ", "Wärmeleitfähigkeit λ", !has_share || is_entered(segment.lambda)),
                ("mu", "Vapour resistance factor μ", "Wasserdampf-Diffusionswiderstandszahl μ", !has_share || is_entered(segment.mu)),
            ] {
                if !entered {
                    entries.push(SubjectRef::new(
                        &segment.id,
                        segment_field_path(&element.id, &layer.id, &segment.id, field),
                        loc(&format!("{en} of segment '{}'", segment.id), &format!("{de} des Abschnitts '{}'", segment.id)),
                    ));
                }
            }
        }
    }
    entries
}
