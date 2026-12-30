//! 🚰️ VDI 3805 valve, radiator and pump sheet checks.

use super::*;
use semio_s_artifact_norm_vdi3805_checks::names::{attribute_field_name, unit_sign};

/// 💧️ The density of cold water [kg/m³], the water pump data are given for.
const WATER_KG_M3: f64 = 1000.0;
/// 🌍️ The acceleration of gravity [m/s²].
const GRAVITY_M_S2: f64 = 9.81;

/// 💧 A volume flow in m³/h as a row compares it. The shared quantities know no volume flow, so the title of the row names the unit.
fn hourly(flow_m3_h: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, flow_m3_h)
}

/// 🎚️ Orders the authority limits within 0 to 1; a lower limit of 0 is never proposed, because it reads like a forgotten entry.
fn authority_remedies(article: &str, attrs: &ValveHeatingAttributes) -> Vec<Remedy> {
    let (first, second) = (attrs.authority_min.clamp(0.0, 1.0), attrs.authority_max.clamp(0.0, 1.0));
    let (low, high) = (first.min(second), first.max(second));
    let (low, high) = if low < high { (low, high) } else if low < 1.0 { (low, 1.0) } else { (0.0, 1.0) };
    if low == 0.0 {
        return vec![Remedy::advisory(
            SubjectRef::new(article, attr_leaf_path(article, "authorityMin"), copy("Minimum authority", "Kleinste Ventilautorität")),
            copy("Enter both authority limits from the supplier data, above 0 and at most 1.", "Beide Grenzen der Ventilautorität aus den Herstellerdaten eintragen, über 0 und höchstens 1."),
        )];
    }
    let write = |leaf: &str, name: LocalizedCopy, current: f64, required: f64| Write { target: SubjectRef::new(article, attr_leaf_path(article, leaf), name), kind: QuantityKind::Dimensionless, current, required };
    let writes = [
        write("authorityMin", copy("Minimum authority", "Kleinste Ventilautorität"), attrs.authority_min, low),
        write("authorityMax", copy("Maximum authority", "Größte Ventilautorität"), attrs.authority_max, high),
    ];
    joint(
        SubjectRef::new(article, product_path(article, "configuration.attributes"), copy("Valve authority range", "Ventilautoritätsbereich")),
        writes.into_iter().filter(|write| write.current != write.required).collect(),
        copy("Order the authority limits within 0 to 1.", "Grenzen der Ventilautorität innerhalb von 0 bis 1 ordnen."),
    )
}

/// 📈️ Brings the highest curve point to kvs: lowers every point above it, or raises the highest one.
fn kvs_curve_remedies(curve_id: &str, curve: &CharacteristicCurve, kvs: f64) -> Vec<Remedy> {
    let action = copy("Match the highest curve point to kvs.", "Höchsten Kennlinienpunkt an kvs angleichen.");
    if !(kvs > 0.0) {
        return vec![Remedy::advisory(curve_subject(curve_id), action)];
    }
    let above: Vec<usize> = (0..curve.points.len()).filter(|index| curve.points[*index].y > kvs).collect();
    let highest = (0..curve.points.len()).max_by(|a, b| curve.points[*a].y.total_cmp(&curve.points[*b].y));
    let moved = if above.is_empty() { highest.into_iter().collect() } else { above };
    let writes = moved.into_iter().map(|index| Write { target: curve_point_subject(curve_id, index, "y"), kind: QuantityKind::Dimensionless, current: curve.points[index].y, required: kvs }).collect();
    joint(curve_subject(curve_id), writes, action)
}

/// 📍️ Moves a point to x ≥ 0 and into 0 ≤ y ≤ `top`.
fn point_remedies(curve_id: &str, index: usize, point: &CurvePoint, top: f64) -> Vec<Remedy> {
    let writes = [("x", point.x, point.x.max(0.0)), ("y", point.y, point.y.max(0.0).min(top.max(0.0)))]
        .into_iter()
        .filter(|(_, current, required)| current != required)
        .map(|(axis, current, required)| Write { target: curve_point_subject(curve_id, index, axis), kind: QuantityKind::Dimensionless, current, required })
        .collect();
    joint(curve_subject(curve_id), writes, copy("Move the point into the admitted range.", "Punkt in den zulässigen Bereich verschieben."))
}

/// ⚙️ Caps an efficiency above 1; a missing one comes from the supplier.
fn efficiency_remedy(article: &str, efficiency: f64) -> Remedy {
    let target = SubjectRef::new(article, attr_leaf_path(article, "hydraulicEfficiency"), copy("Hydraulic efficiency", "Hydraulischer Wirkungsgrad"));
    if efficiency > 1.0 {
        return Remedy::at_most(target, Quantity::new(QuantityKind::Dimensionless, efficiency), Quantity::new(QuantityKind::Dimensionless, 1.0), copy("Lower the hydraulic efficiency to at most 1.", "Hydraulischen Wirkungsgrad auf höchstens 1 senken."));
    }
    Remedy::advisory(target, copy("Enter the hydraulic efficiency from the supplier data.", "Hydraulischen Wirkungsgrad aus den Herstellerdaten eintragen."))
}

/// 📈️ A flow characteristic over the stroke is judged against kvs by its name or by its units, so a new name does not switch the comparison off.
fn is_kvs_curve(curve_id: &str, curve: &CharacteristicCurve) -> bool {
    curve_id.contains("kvs") || (curve.x_unit.symbol == "%" && (curve.y_unit.symbol == "m3/h" || curve.y_unit.kind == VdiQuantityKind::Volume))
}

pub(super) fn check_valve(document: &Vdi3805Snapshot, product: &CatalogueProduct, attrs: &ValveHeatingAttributes) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let article = product.id.as_str();
    let subject = subject_product(product);
    let part = part_label(2);

    let dn_ok = VALVE_DN_SERIES.contains(&attrs.dn);
    let nearest = nearest_dn(attrs.dn);
    let mut dn_builder = CheckResult::assess(format!("vdi3805.2.dn.{article}"), part.clone(), clause("2", "4.2.1"), subject.clone(), copy("Nominal diameter DN series", "Nennweite DN-Reihe"))
        .annex(ANNEX)
        .utilization(Quantity::new(QuantityKind::Dimensionless, if dn_ok { 1.0 } else { 2.0 }), Quantity::new(QuantityKind::Dimensionless, 1.0));
    if dn_ok {
        dn_builder = dn_builder.explanation(copy(format!("DN {} is in the series of this program.", attrs.dn), format!("DN {} liegt in der Reihe dieses Programms.", attrs.dn)));
    } else {
        dn_builder = dn_builder
            .explanation(copy(format!("DN {} is not in the series of this program.", attrs.dn), format!("DN {} ist nicht in der Reihe dieses Programms.", attrs.dn)))
            .remedy(Remedy::exactly(
                SubjectRef::new(article, product_path(article, "configuration.attributes.dn"), copy("Nominal diameter", "Nennweite")),
                Quantity::new(QuantityKind::Dimensionless, attrs.dn as f64),
                Quantity::new(QuantityKind::Dimensionless, nearest as f64),
                copy(format!("Change DN from {} to {}.", attrs.dn, nearest), format!("DN von {} auf {} ändern.", attrs.dn, nearest)),
            ));
    }
    out.push(unsourced(dn_builder.build(), "the series of nominal diameters", "die Reihe der Nennweiten"));

    let kvs_row = kvs_min_row(if dn_ok { attrs.dn } else { nearest });
    let min_kvs = registry_limit(&kvs_row);
    let kvs_h = attrs.kvs_m3_h();
    let mut kvs_builder = CheckResult::assess(format!("vdi3805.2.kvs.{article}"), part.clone(), clause("2", "4.2.2"), subject.clone(), copy("Flow coefficient kvs in m³/h", "Durchflusskoeffizient kvs in m³/h"))
        .annex(ANNEX)
        .minimum(hourly(kvs_h), hourly(min_kvs));
    if kvs_h + 1e-12 >= min_kvs {
        kvs_builder = kvs_builder.explanation(copy(format!("kvs = {kvs_h:.3} m³/h ≥ {min_kvs:.3} m³/h for DN {}.", attrs.dn), format!("kvs = {} m³/h ≥ {} m³/h für DN {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{kvs_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{min_kvs:.3}")), attrs.dn)));
    } else {
        kvs_builder = kvs_builder
            .explanation(copy(format!("kvs = {kvs_h:.3} m³/h is below the minimum {min_kvs:.3} m³/h of this program.",), format!("kvs = {} m³/h liegt unter dem Minimum {} m³/h dieses Programms.", semio_s_plugin_norm_compliance::german_number(format_args!("{kvs_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{min_kvs:.3}")))))
            .remedy(Remedy::at_least(
                SubjectRef::new(article, product_path(article, "configuration.attributes.kvsM3S"), copy("Flow coefficient kvs", "Durchflusskoeffizient kvs")),
                Quantity::new(QuantityKind::Volume, attrs.kvs_m3_s),
                Quantity::new(QuantityKind::Volume, min_kvs / 3600.0),
                copy(format!("Increase kvs from {kvs_h:.3} m³/h to at least {min_kvs:.3} m³/h."), format!("kvs von {} m³/h auf mindestens {} m³/h erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{kvs_h:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{min_kvs:.3}")))),
            ));
    }
    if attrs.dn == 0 && kvs_h + 1e-12 >= min_kvs {
        kvs_builder = left_open(kvs_builder, vec![SubjectRef::new(article, attr_leaf_path(article, "dn"), copy("Nominal diameter", "Nennweite"))]);
    }
    out.push(rests_on_rows(kvs_h < 0.0, kvs_builder.build(), &[&kvs_row]));

    let pc_ok = !attrs.pressure_class.trim().is_empty();
    let mut pc = CheckResult::assess(format!("vdi3805.2.pn.{article}"), part.clone(), clause("2", "4.2.3"), subject.clone(), copy("Pressure class", "Druckstufe"))
        .annex(ANNEX)
        .status(if pc_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if pc_ok {
        let name = semio_s_artifact_norm_vdi3805_checks::names::pressure_class_name(&attrs.pressure_class);
        pc = pc.explanation(copy(format!("Pressure class: {}.", name.en), format!("Druckstufe: {}.", name.de)));
    } else {
        pc = pc
            .explanation(copy("Pressure class is empty.", "Druckstufe fehlt."))
            .remedy(Remedy::one_of(
                SubjectRef::new(article, product_path(article, "configuration.attributes.pressureClass"), copy("Pressure class", "Druckstufe")),
                codes(PRESSURE_CLASS_CODES),
                copy("Set pressure class to a PN series value (e.g. PN16).", "Druckstufe auf einen PN-Wert setzen (z. B. PN16)."),
            ));
    }
    out.push(unsourced(pc.build(), "the list of pressure classes", "die Liste der Druckstufen"));

    let ct = attrs.connection_type.as_str();
    let ct_name = semio_s_artifact_norm_vdi3805_checks::names::connection_type_name(ct);
    let ct_ord = CONNECTION_TYPE_CODES.iter().position(|c| *c == ct).map(|i| (i + 1) as f64).unwrap_or(0.0);
    let ct_ok = ct_ord > 0.0;
    let mut ct_check = CheckResult::assess(format!("vdi3805.2.connectionType.{article}"), part.clone(), clause("2", "4.2.5"), subject.clone(), copy("Connection type", "Anschlussart"))
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Dimensionless, ct_ord), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(if ct_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if ct_ok {
        ct_check = ct_check.explanation(copy(format!("Connection type {} is in the code list of this program.", ct_name.en), format!("Die Anschlussart {} steht in der Codeliste dieses Programms.", ct_name.de)));
    } else {
        ct_check = ct_check
            .explanation(copy(
                if ct.is_empty() { "The mandatory connection type is missing in record 210.".into() } else { format!("Connection type `{ct}` is not in the code list of this program.") },
                if ct.is_empty() { "Die Pflichtangabe Anschlussart fehlt in Satz 210.".into() } else { format!("Die Anschlussart `{ct}` steht nicht in der Codeliste dieses Programms.") },
            ))
            .remedy(Remedy::one_of(
                SubjectRef::new(article, product_path(article, "configuration.attributes.connectionType"), copy("Connection type", "Anschlussart")),
                CONNECTION_TYPE_CODES.iter().map(|s| (*s).to_string()).collect(),
                copy("Choose a connection type of the code list.", "Anschlussart aus der Codeliste wählen."),
            ));
    }
    out.push(unsourced(ct_check.build(), "the list of connection types", "die Liste der Anschlussarten"));

    if !attrs.pressure_class.is_empty() && !PRESSURE_CLASS_CODES.iter().any(|c| *c == attrs.pressure_class.as_str()) {
        out.push(unsourced(
            CheckResult::assess(format!("vdi3805.2.pn.domain.{article}"), part.clone(), clause("2", "4.2.3"), subject.clone(), copy("Pressure class domain", "Druckstufen-Wertebereich"))
                .annex(ANNEX)
                .status(CheckStatus::Fail)
                .explanation(copy(format!("Pressure class `{}` is not an admitted PN code.", attrs.pressure_class), format!("Die Druckstufe `{}` ist kein zugelassener PN-Code.", attrs.pressure_class)))
                .remedy(Remedy::one_of(
                    SubjectRef::new(article, product_path(article, "configuration.attributes.pressureClass"), copy("Pressure class", "Druckstufe")),
                    PRESSURE_CLASS_CODES.iter().map(|s| (*s).to_string()).collect(),
                    copy("Choose an admitted PN class (PN6…PN40).", "Zugelassene PN-Klasse wählen (PN6…PN40)."),
                ))
                .build(),
            "the list of pressure classes",
            "die Liste der Druckstufen",
        ));
    }

    let auth_ok = attrs.authority_min < attrs.authority_max && attrs.authority_min >= 0.0 && attrs.authority_max <= 1.0;
    let mut auth = CheckResult::assess(format!("vdi3805.2.authority.{article}"), part.clone(), clause("2", "4.2.4"), subject.clone(), copy("Valve authority range", "Ventilautoritätsbereich"))
        .annex(ANNEX)
        .status(if auth_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if auth_ok {
        auth = auth.explanation(copy(format!("Authority [{}, {}] is valid.", attrs.authority_min, attrs.authority_max), format!("Autorität [{}; {}] ist gültig.", semio_s_plugin_norm_compliance::german_number(attrs.authority_min), semio_s_plugin_norm_compliance::german_number(attrs.authority_max))));
    } else {
        auth = auth
            .explanation(copy(format!("Authority [{}, {}] is invalid.", attrs.authority_min, attrs.authority_max), format!("Autorität [{}; {}] ist ungültig.", semio_s_plugin_norm_compliance::german_number(attrs.authority_min), semio_s_plugin_norm_compliance::german_number(attrs.authority_max))));
        auth = remedied(auth, authority_remedies(article, attrs));
    }
    if auth_ok && attrs.authority_min == 0.0 {
        auth = open_unless_stated(auth, document, vec![SubjectRef::new(article, attr_leaf_path(article, "authorityMin"), copy("Minimum authority", "Kleinste Ventilautorität"))]);
    }
    out.push(auth.build());

    for curve_id in &product.configuration.function_refs {
        if let Some(curve) = document.curves.get(curve_id) {
            let mono = curve.points.windows(2).all(|w| w[1].x + 1e-12 >= w[0].x && w[1].y + 1e-12 >= w[0].y);
            let mut c = CheckResult::assess(format!("vdi3805.2.curve.{article}.{curve_id}"), part.clone(), clause("2", "5.1"), subject.clone(), copy("Characteristic curve monotonicity", "Kennlinien-Monotonie"))
                .annex(ANNEX)
                .status(if mono { CheckStatus::Pass } else { CheckStatus::Fail });
            if mono {
                c = c.explanation(copy(format!("Curve `{curve_id}` never falls."), format!("Kennlinie `{curve_id}` fällt nie.")));
            } else {
                c = c.explanation(copy(format!("Curve `{curve_id}` is not monotonic."), format!("Kennlinie `{curve_id}` ist nicht monoton.")));
                c = remedied(c, curve_order_remedies(curve_id, curve, Course::Rising, copy("Raise the points that run back.", "Zurücklaufende Punkte anheben.")));
            }
            if mono {
                c = open_curve(c, document, curve_id, curve, true);
            }
            out.push(unsourced(c.build(), "a rule for the course of the curve", "eine Regel für den Verlauf der Kennlinie"));
            if is_kvs_curve(curve_id, curve) {
                let ymax = curve.points.iter().map(|p| p.y).fold(0.0_f64, f64::max);
                let band = registry_limit(KVS_BAND);
                let span_ok = attrs.kvs_m3_h() >= 0.0 && (ymax - attrs.kvs_m3_h()).abs() <= attrs.kvs_m3_h().max(1.0) * band + 1e-9;
                let mut ks = CheckResult::assess(format!("vdi3805.2.curve.kvsMatch.{article}.{curve_id}"), part.clone(), clause("2", "5.1"), subject.clone(), copy("kvs curve endpoint in m³/h", "kvs-Kennlinienendpunkt in m³/h"))
                    .annex(ANNEX)
                    .minimum(hourly(ymax), hourly(attrs.kvs_m3_h() * (1.0 - band)))
                    .status(if span_ok { CheckStatus::Pass } else { CheckStatus::Fail });
                let ceiling = attrs.kvs_m3_h() + attrs.kvs_m3_h().max(1.0) * band;
                if !span_ok && ymax > ceiling {
                    ks = ks.utilization(hourly(ymax), hourly(ceiling));
                }
                if span_ok {
                    ks = ks.explanation(copy(format!("The largest y of the curve, {ymax:.3}, matches kvs = {:.3} m³/h.", attrs.kvs_m3_h()), format!("Das größte y der Kennlinie, {}, entspricht kvs = {} m³/h.", semio_s_plugin_norm_compliance::german_number(format_args!("{ymax:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", attrs.kvs_m3_h())))));
                } else {
                    ks = ks
                        .explanation(copy(format!("The largest y of the curve, {ymax:.3}, departs from kvs = {:.3} m³/h.", attrs.kvs_m3_h()), format!("Das größte y der Kennlinie, {}, weicht von kvs = {} m³/h ab.", semio_s_plugin_norm_compliance::german_number(format_args!("{ymax:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", attrs.kvs_m3_h())))));
                    ks = remedied(ks, kvs_curve_remedies(curve_id, curve, attrs.kvs_m3_h()));
                }
                out.push(rests_on_rows(attrs.kvs_m3_h() < 0.0, ks.build(), &[KVS_BAND]));
                for (pi, pt) in curve.points.iter().enumerate() {
                    let upper = attrs.kvs_m3_h() * (1.0 + registry_limit(KVS_BAND)) + 1e-9;
                    let in_band = pt.y >= -1e-12 && pt.y <= upper && pt.x >= -1e-12;
                    let mut pb = CheckResult::assess(format!("vdi3805.2.curve.point.{article}.{curve_id}.{pi}"), part.clone(), clause("2", "5.1"), subject.clone(), copy("Curve point envelope", "Kennlinienpunkt-Hüllkurve"))
                        .annex(ANNEX)
                        .utilization(Quantity::new(QuantityKind::Dimensionless, pt.y.max(0.0)), Quantity::new(QuantityKind::Dimensionless, upper.max(1e-9)));
                    if in_band {
                        pb = pb.explanation(copy(format!("Point {} ({:.3}, {:.3}) lies within the kvs envelope.", pi + 1, pt.x, pt.y), format!("Punkt {} ({}; {}) liegt innerhalb der kvs-Hüllkurve.", pi + 1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", pt.x)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", pt.y)))));
                    } else {
                        pb = pb.status(CheckStatus::Fail).explanation(copy(
                            format!("Point {} ({:.3}, {:.3}) lies outside x ≥ 0 and 0 ≤ y ≤ {upper:.3}.", pi + 1, pt.x, pt.y),
                            format!("Punkt {} ({}; {}) liegt außerhalb von x ≥ 0 und 0 ≤ y ≤ {}.", pi + 1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", pt.x)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", pt.y)), semio_s_plugin_norm_compliance::german_number(format_args!("{upper:.3}"))),
                        ));
                        pb = remedied(pb, point_remedies(curve_id, pi, pt, attrs.kvs_m3_h()));
                    }
                    if in_band {
                        pb = open_unless_stated(pb, document, blank_axes(curve_id, pi, pt, true));
                    }
                    out.push(rests_on_rows(pt.x < -1e-12 || pt.y < -1e-12, pb.build(), &[KVS_BAND]));
                }
                let (x_met, x_contradicts, mut repairs) = unit_conditions(curve_id, "x", &curve.x_unit, &[("%", true, 0.01)]);
                let (y_met, y_contradicts, y_repairs) = unit_conditions(curve_id, "y", &curve.y_unit, &[("m3/h", false, 1.0 / 3600.0)]);
                repairs.extend(y_repairs);
                let units_ok = repairs.is_empty();
                let mut xu = CheckResult::assess(format!("vdi3805.2.curve.units.{article}.{curve_id}"), part.clone(), clause("2", "5.1"), subject.clone(), copy("Curve unit metadata", "Kennlinien-Einheitenmetadaten"))
                    .annex(ANNEX)
                    .minimum(Quantity::new(QuantityKind::Dimensionless, (x_met + y_met) as f64), Quantity::new(QuantityKind::Dimensionless, 6.0))
                    .status(if units_ok { CheckStatus::Pass } else { CheckStatus::Fail });
                if units_ok {
                    xu = xu.explanation(copy(
                        format!("Units {} (difference) and {} (absolute) with the factors {} and {} to SI.", unit_sign(&curve.x_unit.symbol), unit_sign(&curve.y_unit.symbol), curve.x_unit.si_factor, curve.y_unit.si_factor),
                        format!("Einheiten {} (Differenz) und {} (absolut) mit den Faktoren {} und {} nach SI.", unit_sign(&curve.x_unit.symbol), unit_sign(&curve.y_unit.symbol), semio_s_plugin_norm_compliance::german_number(curve.x_unit.si_factor), semio_s_plugin_norm_compliance::german_number(curve.y_unit.si_factor)),
                    ));
                } else {
                    xu = xu
                        .explanation(copy(
                            "The kvs curve needs % (difference) on x and m³/h (absolute) on y, each with its factor to SI.",
                            "Die kvs-Kennlinie braucht % (Differenz) auf x und m³/h (absolut) auf y, jeweils mit ihrem Faktor nach SI.",
                        ));
                    xu = remedied(xu, repairs);
                }
                out.push(unsourced_unless(x_contradicts || y_contradicts, xu.build(), "the units of the kvs curve", "die Einheiten der kvs-Kennlinie"));
            } else {
                out.push(
                    CheckResult::assess(format!("vdi3805.2.curve.kvsMatch.{article}.{curve_id}"), part.clone(), clause("2", "5.1"), subject.clone(), copy("kvs curve endpoint", "kvs-Kennlinienendpunkt"))
                        .annex(ANNEX)
                        .not_applicable(copy(
                            format!("Neither the name nor the units of `{curve_id}` identify a kvs curve, so it is not compared with kvs."),
                            format!("Weder Name noch Einheiten von `{curve_id}` weisen eine kvs-Kennlinie aus; sie wird nicht mit kvs verglichen."),
                        ))
                        .build(),
                );
            }
        }
    }
    out
}

pub(super) fn check_radiator(product: &CatalogueProduct, attrs: &RadiatorAttributes) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let article = product.id.as_str();
    let subject = subject_product(product);
    let part = part_label(6);
    let mut phi = CheckResult::assess(format!("vdi3805.6.phi.{article}"), part.clone(), clause("6", "4.1"), subject.clone(), copy("Standard output at 75/65/20 °C", "Normwärmeleistung bei 75/65/20 °C"))
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Power, attrs.standard_output_w), Quantity::new(QuantityKind::Power, 1.0));
    if attrs.standard_output_w >= 1.0 {
        phi = phi.explanation(copy(format!("Φ = {:.0} W at 75/65/20 °C.", attrs.standard_output_w), format!("Φ = {:.0} W bei 75/65/20 °C.", attrs.standard_output_w)));
    } else {
        phi = phi
            .explanation(copy("The standard output is missing or below 1 W.", "Die Normwärmeleistung fehlt oder liegt unter 1 W."))
            .remedy(Remedy::at_least(
                SubjectRef::new(article, product_path(article, "configuration.attributes.standardOutputW"), copy("Standard output", "Normwärmeleistung")),
                Quantity::new(QuantityKind::Power, attrs.standard_output_w),
                Quantity::new(QuantityKind::Power, 1.0),
                copy("Enter the standard output from the supplier data, at least 1 W.", "Normwärmeleistung aus den Herstellerdaten eintragen, mindestens 1 W."),
            ));
    }
    out.push(unsourced_unless(attrs.standard_output_w < 0.0, phi.build(), "a smallest standard output", "eine kleinste Normwärmeleistung"));

    let (n_min, n_max) = (registry_limit(HEAT_EXPONENT_MIN), registry_limit(HEAT_EXPONENT_MAX));
    let n_ok = attrs.heat_exponent_n >= n_min && attrs.heat_exponent_n <= n_max;
    let mut n = CheckResult::assess(format!("vdi3805.6.n.{article}"), part.clone(), clause("6", "4.2"), subject.clone(), copy("Heat exponent n", "Heizexponent n"))
        .annex(ANNEX)
        .utilization(
            Quantity::new(QuantityKind::Dimensionless, attrs.heat_exponent_n),
            Quantity::new(QuantityKind::Dimensionless, n_max),
        )
        .status(if n_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if n_ok {
        n = n.explanation(copy(format!("n = {:.3} within [{n_min}, {n_max}].", attrs.heat_exponent_n), format!("n = {} im Bereich [{}; {}].", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", attrs.heat_exponent_n)), semio_s_plugin_norm_compliance::german_number(n_min), semio_s_plugin_norm_compliance::german_number(n_max))));
    } else {
        let required = attrs.heat_exponent_n.clamp(n_min, n_max);
        n = n
            .explanation(copy(format!("n = {:.3} lies outside {n_min} to {n_max}.", attrs.heat_exponent_n), format!("n = {} liegt außerhalb von {} bis {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", attrs.heat_exponent_n)), semio_s_plugin_norm_compliance::german_number(n_min), semio_s_plugin_norm_compliance::german_number(n_max))))
            .remedy(Remedy::exactly(
                SubjectRef::new(article, product_path(article, "configuration.attributes.heatExponentN"), copy("Heat exponent", "Heizexponent")),
                Quantity::new(QuantityKind::Dimensionless, attrs.heat_exponent_n),
                Quantity::new(QuantityKind::Dimensionless, required),
                copy(format!("Set the heat exponent n within {n_min} to {n_max} (typically 1.3)."), format!("Heizexponent n zwischen {} und {} setzen (typisch 1,3).", semio_s_plugin_norm_compliance::german_number(n_min), semio_s_plugin_norm_compliance::german_number(n_max))),
            ));
    }
    out.push(rests_on_rows(attrs.heat_exponent_n < 0.0, n.build(), &[HEAT_EXPONENT_MIN, HEAT_EXPONENT_MAX]));

    for (leaf, en, de, value, min_v) in [
        ("lengthM", "Radiator length", "Heizkörperlänge", attrs.length_m, 0.1),
        ("heightM", "Radiator height", "Heizkörperhöhe", attrs.height_m, 0.1),
        ("depthM", "Radiator depth", "Heizkörpertiefe", attrs.depth_m, 0.02),
    ] {
        let mut dim = CheckResult::assess(
            format!("vdi3805.6.{leaf}.{article}"),
            part_label(6),
            clause("6", "4.3"),
            subject.clone(),
            copy(en, de),
        )
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Length, value), Quantity::new(QuantityKind::Length, min_v));
        if value + 1e-12 >= min_v {
            dim = dim.explanation(copy(format!("{en} = {value:.3} m."), format!("{de} = {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}")))));
        } else {
            dim = dim
                .explanation(copy(format!("{en} missing or below {min_v} m."), format!("{de} fehlt oder unter {} m.", semio_s_plugin_norm_compliance::german_number(min_v))))
                .remedy(Remedy::at_least(
                    SubjectRef::new(article, attr_leaf_path(article, leaf), copy(en, de)),
                    Quantity::new(QuantityKind::Length, value),
                    Quantity::new(QuantityKind::Length, min_v),
                    copy(format!("Set {} to at least {min_v} m.", en.to_lowercase()), format!("{de} auf mindestens {} m setzen.", semio_s_plugin_norm_compliance::german_number(min_v))),
                ));
        }
        out.push(unsourced_unless(value < 0.0, dim.build(), "a smallest size", "eine kleinste Abmessung"));
    }
    let ct = attrs.connection_type.as_str();
    let ct_name = semio_s_artifact_norm_vdi3805_checks::names::connection_type_name(ct);
    let ct_ord = CONNECTION_TYPE_CODES.iter().position(|c| *c == ct).map(|i| (i + 1) as f64).unwrap_or(0.0);
    let ct_ok = ct_ord > 0.0;
    let mut ct_check = CheckResult::assess(format!("vdi3805.6.connectionType.{article}"), part_label(6), clause("6", "4.4"), subject.clone(), copy("Connection type", "Anschlussart"))
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Dimensionless, ct_ord), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(if ct_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if ct_ok {
        ct_check = ct_check.explanation(copy(format!("Connection type {} is admitted.", ct_name.en), format!("Die Anschlussart {} ist zugelassen.", ct_name.de)));
    } else {
        ct_check = ct_check
            .explanation(copy("The connection type is missing or not in the code list.", "Die Anschlussart fehlt oder steht nicht in der Codeliste."))
            .remedy(Remedy::one_of(
                SubjectRef::new(article, product_path(article, "configuration.attributes.connectionType"), copy("Connection type", "Anschlussart")),
                CONNECTION_TYPE_CODES.iter().map(|s| (*s).to_string()).collect(),
                copy("Choose a connection type of the code list.", "Anschlussart aus der Codeliste wählen."),
            ));
    }
    out.push(unsourced(ct_check.build(), "the list of connection types", "die Liste der Anschlussarten"));
    out
}

/// ⚡️ A pump cannot give water more power than its motor has: P ≥ ρ · g · Q · H, with cold water at 1000 kg/m³ and nominal flow and head as one operating point. Physics, no clause of VDI 3805: an impossible motor power fails, any other stays open, because the losses are not in this bound.
fn hydraulic_power(product: &CatalogueProduct, attrs: &PumpHeatingAttributes) -> CheckResult {
    let article = product.id.as_str();
    let entry = |leaf: &str| SubjectRef::new(article, attr_leaf_path(article, leaf), attribute_field_name(leaf));
    let motor = || entry("motorPowerW");
    let check = CheckResult::assess(format!("vdi3805.4.hydraulicPower.{article}"), part_label(4), semio_s_plugin_norm_compliance::ClauseId::new("P ≥ ρ · g · Q · H", "", ""), subject_product(product), copy("Motor power and hydraulic power (physics)", "Motorleistung und hydraulische Leistung (Physik)")).annex(ANNEX);
    let missing: Vec<SubjectRef> = [
        (attrs.nominal_flow_m3_s > 0.0, entry("nominalFlowM3S")),
        (attrs.nominal_head_m > 0.0, entry("nominalHeadM")),
        (attrs.motor_power_w != 0.0, motor()),
    ]
    .into_iter()
    .filter_map(|(entered, field)| (!entered).then_some(field))
    .collect();
    if !missing.is_empty() {
        let LocalizedCopy { en, de } = labels(&missing);
        return left_open(check, missing).explanation(copy(format!("Without a value above 0: {en}. The check stays open."), format!("Ohne Wert über 0: {de}. Der Nachweis bleibt offen."))).build();
    }
    let (needed, held) = (WATER_KG_M3 * GRAVITY_M_S2 * attrs.nominal_flow_m3_s * attrs.nominal_head_m, attrs.motor_power_w);
    let impossible = held < needed;
    let (end_en, end_de) = if impossible {
        ("A pump cannot give more power than its motor. One of the three entries is wrong.", "Eine Pumpe kann nicht mehr Leistung abgeben als ihr Motor. Einer der drei Einträge ist falsch.")
    } else {
        ("This does not show that the motor is large enough, because the losses of the pump are not included. The check stays open.", "Das belegt nicht, dass der Motor ausreicht, denn die Verluste der Pumpe sind nicht enthalten. Der Nachweis bleibt offen.")
    };
    let check = check
        .minimum(Quantity::new(QuantityKind::Power, held), Quantity::new(QuantityKind::Power, needed))
        .status(if impossible { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis })
        .explanation(copy(
            format!("Nominal flow and head as one operating point give water of 1000 kg/m³ a hydraulic power of {needed:.2} W; the motor has {held} W. {end_en} This is physics, not a clause of VDI 3805."),
            format!("Nennvolumenstrom und Nennförderhöhe als ein Betriebspunkt ergeben bei Wasser mit 1000 kg/m³ eine hydraulische Leistung von {} W; der Motor hat {} W. {end_de} Das ist Physik, keine Bestimmung der VDI 3805.", semio_s_plugin_norm_compliance::german_number(format_args!("{needed:.2}")), semio_s_plugin_norm_compliance::german_number(held)),
        ));
    if !impossible {
        return check.build();
    }
    let least = needed.ceil();
    check
        .remedy(Remedy::at_least(
            motor(),
            Quantity::new(QuantityKind::Power, held),
            Quantity::new(QuantityKind::Power, least),
            copy(format!("Check flow, head and motor power against the supplier data; the motor needs at least {least} W."), format!("Volumenstrom, Förderhöhe und Motorleistung mit den Herstellerdaten vergleichen; der Motor braucht mindestens {} W.", semio_s_plugin_norm_compliance::german_number(least))),
        ))
        .build()
}

pub(super) fn check_pump(document: &Vdi3805Snapshot, product: &CatalogueProduct, attrs: &PumpHeatingAttributes) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let article = product.id.as_str();
    let subject = subject_product(product);
    let part = part_label(4);
    let mut flow = CheckResult::assess(format!("vdi3805.4.q.{article}"), part.clone(), clause("4", "4.1"), subject.clone(), copy("Nominal volume flow in m³/h", "Nennvolumenstrom in m³/h"))
        .annex(ANNEX)
        .minimum(hourly(attrs.nominal_flow_m3_s * 3600.0), hourly(1e-6 * 3600.0));
    if attrs.nominal_flow_m3_s >= 1e-6 {
        flow = flow.explanation(copy(format!("The nominal flow is {:.3} m³/h.", attrs.nominal_flow_m3_s * 3600.0), format!("Der Nennvolumenstrom beträgt {} m³/h.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", attrs.nominal_flow_m3_s * 3600.0)))));
    } else {
        flow = flow
            .explanation(copy("The nominal flow is missing or below 0.000001 m³/s.", "Der Nennvolumenstrom fehlt oder liegt unter 0,000001 m³/s."))
            .remedy(Remedy::at_least(
                SubjectRef::new(article, product_path(article, "configuration.attributes.nominalFlowM3S"), copy("Nominal flow", "Nennvolumenstrom")),
                Quantity::new(QuantityKind::Volume, attrs.nominal_flow_m3_s),
                Quantity::new(QuantityKind::Volume, 1e-6),
                copy("Enter the nominal flow from the supplier data, at least 0.000001 m³/s.", "Nennvolumenstrom aus den Herstellerdaten eintragen, mindestens 0,000001 m³/s."),
            ));
    }
    out.push(unsourced_unless(attrs.nominal_flow_m3_s < 0.0, flow.build(), "a smallest nominal flow", "einen kleinsten Nennvolumenstrom"));

    let eta_ok = attrs.hydraulic_efficiency > 0.0 && attrs.hydraulic_efficiency <= 1.0;
    let mut eta = CheckResult::assess(format!("vdi3805.4.eta.{article}"), part.clone(), clause("4", "4.2"), subject.clone(), copy("Hydraulic efficiency", "Hydraulischer Wirkungsgrad"))
        .annex(ANNEX)
        .utilization(Quantity::new(QuantityKind::Dimensionless, attrs.hydraulic_efficiency), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(if eta_ok { CheckStatus::Pass } else { CheckStatus::Fail });
    if eta_ok {
        eta = eta.explanation(copy(format!("The hydraulic efficiency is {:.3}.", attrs.hydraulic_efficiency), format!("Der hydraulische Wirkungsgrad beträgt {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", attrs.hydraulic_efficiency)))));
    } else {
        eta = eta
            .explanation(copy("Hydraulic efficiency must be in (0, 1].", "Hydraulischer Wirkungsgrad muss in (0; 1] liegen."))
            .remedy(efficiency_remedy(article, attrs.hydraulic_efficiency));
    }
    out.push(eta.build());

    for (leaf, en, de, value, min_v, kind, unit) in [
        ("dnSuction", "Suction DN", "Saugseitige DN", attrs.dn_suction as f64, 10.0, QuantityKind::Dimensionless, ""),
        ("dnDischarge", "Discharge DN", "Druckseitige DN", attrs.dn_discharge as f64, 10.0, QuantityKind::Dimensionless, ""),
        ("nominalHeadM", "Nominal head", "Nennförderhöhe", attrs.nominal_head_m, 0.5, QuantityKind::Length, " m"),
        ("motorPowerW", "Motor power", "Motorleistung", attrs.motor_power_w, 10.0, QuantityKind::Power, " W"),
    ] {
        let mut c = CheckResult::assess(
            format!("vdi3805.4.{leaf}.{article}"),
            part.clone(),
            clause("4", "4.3"),
            subject.clone(),
            copy(en, de),
        )
        .annex(ANNEX)
        .minimum(Quantity::new(kind, value), Quantity::new(kind, min_v));
        if value + 1e-12 >= min_v {
            c = c.explanation(copy(format!("{en} = {value}{unit}."), format!("{de} = {}{unit}.", semio_s_plugin_norm_compliance::german_number(value))));
        } else {
            c = c
                .explanation(copy(format!("{en} must be ≥ {min_v}{unit}."), format!("{de} muss ≥ {}{unit} sein.", semio_s_plugin_norm_compliance::german_number(min_v))))
                .remedy(Remedy::at_least(
                    SubjectRef::new(article, attr_leaf_path(article, leaf), copy(en, de)),
                    Quantity::new(kind, value),
                    Quantity::new(kind, min_v),
                    copy(format!("{en}: set at least {min_v}{unit}."), format!("{de} auf mindestens {}{unit} setzen.", semio_s_plugin_norm_compliance::german_number(min_v))),
                ));
        }
        out.push(unsourced_unless(value < 0.0, c.build(), "this smallest value", "diesen Mindestwert"));
    }

    out.push(hydraulic_power(product, attrs));

    let named = attrs.qh_curve_ref.clone().filter(|curve_id| !curve_id.trim().is_empty());
    let qh_ref = named.clone().or_else(|| product.configuration.function_refs.first().cloned());
    let resolved = named.as_deref().is_some_and(|curve_id| document.curves.contains_key(curve_id));
    let mut qhref = CheckResult::assess(format!("vdi3805.4.qhCurveRef.{article}"), part.clone(), clause("4", "5.1"), subject.clone(), copy("Q-H curve reference", "Q-H-Kennlinienreferenz"))
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Dimensionless, if resolved { 1.0 } else { 0.0 }), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .explanation(match (&named, &qh_ref) {
            (Some(curve_id), _) if resolved => copy(format!("The Q-H curve `{curve_id}` exists."), format!("Die Q-H-Kennlinie `{curve_id}` existiert.")),
            (Some(curve_id), _) => copy(format!("The Q-H curve `{curve_id}` does not exist."), format!("Die Q-H-Kennlinie `{curve_id}` existiert nicht.")),
            (None, Some(curve_id)) => copy(format!("The reference to the Q-H curve is missing. The first curve reference `{curve_id}` is assessed instead."), format!("Der Verweis auf die Q-H-Kennlinie fehlt. Stattdessen wird der erste Kennlinienverweis `{curve_id}` bewertet.")),
            (None, None) => copy("The reference to the Q-H curve is missing.", "Der Verweis auf die Q-H-Kennlinie fehlt."),
        });
    if !resolved {
        qhref = qhref.remedy(choice(
            SubjectRef::new(article, product_path(article, "configuration.attributes.qhCurveRef"), copy("Q-H curve reference", "Q-H-Kennlinienreferenz")),
            document.curves.keys().take(MOST_CHOICES + 1).cloned().collect(),
            copy("Choose an existing curve.", "Vorhandene Kennlinie wählen."),
        ));
    }
    out.push(unsourced_unless(named.is_some(), qhref.build(), "the reference to the Q-H curve as a mandatory entry", "den Verweis auf die Q-H-Kennlinie als Pflichtangabe"));
    if let Some(curve_id) = qh_ref.as_ref() {
        if let Some(curve) = document.curves.get(curve_id) {
            let mono = curve.points.windows(2).all(|w| w[1].x >= w[0].x && w[1].y <= w[0].y);
            let (steps, falling) = (curve.points.len().saturating_sub(1), curve.points.windows(2).filter(|w| w[1].x >= w[0].x && w[1].y <= w[0].y).count());
            let mut c = CheckResult::assess(format!("vdi3805.4.qh.{article}"), part.clone(), clause("4", "5.1"), subject.clone(), copy("Q-H curve shape", "Q-H-Kennlinie"))
                .annex(ANNEX)
                .minimum(Quantity::new(QuantityKind::Dimensionless, (falling + 1) as f64), Quantity::new(QuantityKind::Dimensionless, (steps + 1) as f64))
                .status(if mono { CheckStatus::Pass } else { CheckStatus::Fail });
            if mono {
                c = c.explanation(copy(format!("Curve `{curve_id}`: the head does not rise with the flow."), format!("Kennlinie `{curve_id}`: Die Förderhöhe steigt nicht mit dem Volumenstrom.")));
            } else {
                c = c.explanation(copy(format!("Curve `{curve_id}`: the points must be ordered by flow and the head must not rise with it."), format!("Kennlinie `{curve_id}`: Die Punkte müssen nach dem Volumenstrom geordnet sein, und die Förderhöhe darf nicht mit ihm steigen.")));
                c = remedied(c, curve_order_remedies(curve_id, curve, Course::Falling, copy("Move the points that run back or rise.", "Zurücklaufende oder ansteigende Punkte verschieben.")));
            }
            if mono {
                c = open_curve(c, document, curve_id, curve, false);
            }
            out.push(unsourced(c.build(), "a rule for the course of the curve", "eine Regel für den Verlauf der Kennlinie"));

            let (x_met, x_contradicts, mut repairs) = unit_conditions(curve_id, "x", &curve.x_unit, &[("%", true, 0.01), ("m3/h", false, 1.0 / 3600.0)]);
            let (y_met, y_contradicts, y_repairs) = unit_conditions(curve_id, "y", &curve.y_unit, &[("m", false, 1.0)]);
            repairs.extend(y_repairs);
            let units_ok = repairs.is_empty();
            let mut u = CheckResult::assess(
                format!("vdi3805.4.qh.units.{article}.{curve_id}"),
                part.clone(),
                clause("4", "5.1"),
                subject.clone(),
                copy("Q-H curve units", "Q-H-Kennlinieneinheiten"),
            )
            .annex(ANNEX)
            .minimum(Quantity::new(QuantityKind::Dimensionless, (x_met + y_met) as f64), Quantity::new(QuantityKind::Dimensionless, 6.0))
            .status(if units_ok { CheckStatus::Pass } else { CheckStatus::Fail });
            if units_ok {
                u = u.explanation(copy(
                    format!("Units {} and {} with the factors {} and {} to SI.", unit_sign(&curve.x_unit.symbol), unit_sign(&curve.y_unit.symbol), curve.x_unit.si_factor, curve.y_unit.si_factor),
                    format!("Einheiten {} und {} mit den Faktoren {} und {} nach SI.", unit_sign(&curve.x_unit.symbol), unit_sign(&curve.y_unit.symbol), semio_s_plugin_norm_compliance::german_number(curve.x_unit.si_factor), semio_s_plugin_norm_compliance::german_number(curve.y_unit.si_factor)),
                ));
            } else {
                u = u.explanation(copy(
                    "The Q-H curve needs % (difference) or m³/h (absolute) on x and m (absolute) on y, each with its factor to SI.",
                    "Die Q-H-Kennlinie braucht % (Differenz) oder m³/h (absolut) auf x und m (absolut) auf y, jeweils mit ihrem Faktor nach SI.",
                ));
                u = remedied(u, repairs);
            }
            out.push(unsourced_unless(x_contradicts || y_contradicts, u.build(), "the units of the Q-H curve", "die Einheiten der Q-H-Kennlinie"));
            for (axis, pt) in curve.points.iter().enumerate() {
                let mut pb = CheckResult::assess(
                    format!("vdi3805.4.qh.point.{article}.{curve_id}.{axis}"),
                    part.clone(),
                    clause("4", "5.1"),
                    subject.clone(),
                    copy("Q-H curve point", "Q-H-Kennlinienpunkt"),
                )
                .annex(ANNEX)
                .minimum(Quantity::new(QuantityKind::Dimensionless, pt.x.min(pt.y)), Quantity::new(QuantityKind::Dimensionless, 0.0))
                .status(if pt.x >= -1e-12 && pt.y >= -1e-12 { CheckStatus::Pass } else { CheckStatus::Fail });
                if pt.x < -1e-12 || pt.y < -1e-12 {
                    pb = pb.explanation(copy("Flow and head of a point must not be negative.", "Volumenstrom und Förderhöhe eines Punkts dürfen nicht negativ sein."));
                    pb = remedied(pb, point_remedies(curve_id, axis, pt, f64::INFINITY));
                } else {
                    pb = pb.explanation(copy(
                        format!("Point {} at Q = {:.4}, H = {:.4}.", axis + 1, pt.x, pt.y),
                        format!("Punkt {} bei Q = {}; H = {}.", axis + 1, semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", pt.x)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", pt.y))),
                    ));
                    pb = open_unless_stated(pb, document, blank_axes(curve_id, axis, pt, false));
                }
                out.push(pb.build());
            }
        }
    }
    out
}
