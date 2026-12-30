//! 🎯️ Ground investigation derivation (EN 1997-2 Annex D, GI-03, GI-06, GI-07, GI-13): characteristic c_u and φ′ of a layer from the CPT and SPT readings inside it, and the typed basis (declared or derived) that decides which value the checks use. The samples of the statistics are the independent values per investigation point (the mean of the readings of one sounding inside the layer, spatial averaging), never the autocorrelated readings themselves; the rule is the registry row `ndp.en1997.2.characteristic-samples-per-sounding`, unverified.

use super::*;
use semio_s_artifact_norm_en1997_model::{CharacteristicParameter, Investigation, InvestigationKind, ParameterBasis};
use std::borrow::Cow;

/// 🔢️ Number of independent samples per layer from which the statistical derivation with the Student t factor applies, an own assumption in the registry; fewer samples give the cautious estimate, the lowest reading inside the layer. Two samples are the fewest with a deviation.
pub fn min_samples() -> usize {
    catalogue::registered("2.4.5.2.min-samples").max(2.0) as usize
}

/// 🔖️ Registry row: independent samples one investigation point contributes to a layer (1 = the mean of its readings in the layer; k > 1 = k depth segments of one sounding, the scale-of-fluctuation reading), unverified.
pub const SAMPLES_PER_SOUNDING_ID: &str = "ndp.en1997.2.characteristic-samples-per-sounding";

/// 🧮️ How a characteristic value was reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Statistical,
    Cautious,
}

/// 📈️ One independent sample of an investigation point: the mean value of its readings inside the layer (or of one depth segment of them) at their mean depth.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub investigation: String,
    pub depth: f64,
    pub value: f64,
}

/// 🎯️ Characteristic value of one parameter of one layer with the samples it rests on.
#[derive(Clone, Debug, PartialEq)]
pub struct Derived {
    pub samples: Vec<Sample>,
    pub readings: usize,
    pub rejected: usize,
    pub method: Method,
    pub mean: f64,
    pub variation: f64,
    pub kn: f64,
    pub characteristic: f64,
}

/// 🧭️ The outcome of a typed basis row: what the layer declares and what the investigations give.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolution {
    pub layer_id: String,
    pub parameter: CharacteristicParameter,
    pub declared: f64,
    pub derived: Option<Derived>,
}

impl Resolution {
    pub fn value(&self) -> f64 {
        self.derived.as_ref().map_or(0.0, |d| d.characteristic)
    }
}

/// 💧️ Unit weight of water [N/m³] of the annex (9.81 kN/m³ EN, 10 kN/m³ DE).
pub fn gamma_w_n_m3(annex: AnnexChoice) -> f64 {
    if annex == AnnexChoice::De { 10_000.0 } else { 9_810.0 }
}

/// 🧱️ Effective vertical stress σ′v0 [Pa] at `depth` from the layer unit weights γ above and γ′ below the groundwater level.
pub fn effective_stress_pa(layers: &[SoilLayer], gwl: f64, depth: f64) -> f64 {
    layers
        .iter()
        .map(|l| {
            let (top, bottom) = (l.depth_top, l.depth_bottom.min(depth));
            let thickness = (bottom - top).max(0.0);
            let dry = (bottom.min(gwl) - top).clamp(0.0, thickness);
            l.gamma * dry + l.gamma_prime * (thickness - dry)
        })
        .sum()
}

/// 🧱️ Total vertical stress σv0 [Pa] at `depth`: the effective stress plus the pore pressure below the groundwater level.
pub fn total_stress_pa(layers: &[SoilLayer], gwl: f64, annex: AnnexChoice, depth: f64) -> f64 {
    effective_stress_pa(layers, gwl, depth) + gamma_w_n_m3(annex) * (depth - gwl).max(0.0)
}

/// 🔩️ Cone factor N_kt of a layer: its own value, or the registry row `ndp.en1997.2.cpt-nkt` when the layer names none.
pub fn cone_factor(layer: &SoilLayer, annex: AnnexChoice) -> f64 {
    if layer.cpt_nkt > 0.0 { layer.cpt_nkt } else { semio_s_plugin_norm_compliance::ndp_number(catalogue::investigation::CPT_NKT_ID, annex) }
}

fn layer_containing(layers: &[SoilLayer], depth: f64) -> Option<&SoilLayer> {
    layers.iter().find(|l| depth >= l.depth_top && depth < l.depth_bottom)
}

/// 📈️ c_u [Pa] at every CPT reading of an investigation: (q_t − σv0)/N_kt with σv0 from the layer unit weights and N_kt of the layer at the depth; readings outside the layers or with q_t ≤ σv0 are left out of the profile.
pub fn cu_profile(doc: &En1997Snapshot, investigation: &Investigation) -> Vec<(f64, f64)> {
    if investigation.kind != InvestigationKind::Cpt {
        return Vec::new();
    }
    investigation
        .readings
        .iter()
        .filter_map(|r| {
            let layer = layer_containing(&doc.layers, r.depth)?;
            let net = r.measurement - total_stress_pa(&doc.layers, doc.groundwater_level, doc.annex, r.depth);
            (net > 0.0).then(|| (r.depth, net / cone_factor(layer, doc.annex)))
        })
        .collect()
}

/// 📈️ (N1)60 at every SPT reading of an investigation.
pub fn n1_60_profile(doc: &En1997Snapshot, investigation: &Investigation) -> Vec<(f64, f64)> {
    if investigation.kind != InvestigationKind::Spt {
        return Vec::new();
    }
    investigation.readings.iter().map(|r| (r.depth, part_2::n1_60(r.measurement, effective_stress_pa(&doc.layers, doc.groundwater_level, r.depth)))).collect()
}

/// 📈️ φ′ [°] at every CPT (Kulhawy-Mayne) and SPT (Hatanaka-Uchida from (N1)60) reading of an investigation.
pub fn phi_profile(doc: &En1997Snapshot, investigation: &Investigation) -> Vec<(f64, f64)> {
    investigation
        .readings
        .iter()
        .filter_map(|r| {
            let sigma = effective_stress_pa(&doc.layers, doc.groundwater_level, r.depth);
            match investigation.kind {
                InvestigationKind::Cpt => (r.measurement > 0.0 && sigma > 0.0).then(|| (r.depth, part_2::phi_from_cpt_deg(r.measurement, sigma))),
                InvestigationKind::Spt => (r.measurement > 0.0 && sigma > 0.0).then(|| (r.depth, part_2::phi_from_spt_deg(r.measurement, sigma))),
                InvestigationKind::Borehole => None,
            }
        })
        .collect()
}

/// 🎯️ Characteristic value of the independent samples: the statistical value X_m(1 − k_n·V_x) with the Student t factor of `n − 1` degrees of freedom from `n ≥` [`min_samples`] samples, below that the lowest of the `readings` inside the layer (cautious estimate); `None` without samples.
pub fn characteristic(samples: Vec<Sample>, lowest: f64, readings: usize, rejected: usize) -> Option<Derived> {
    if samples.is_empty() {
        return None;
    }
    let values: Vec<f64> = samples.iter().map(|s| s.value).collect();
    if values.len() >= min_samples() {
        let (mean, _, variation, kn, xk) = catalogue::investigation::characteristic_value(&values, false, None);
        return Some(Derived { samples, readings, rejected, method: Method::Statistical, mean, variation, kn, characteristic: xk.min(mean) });
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    Some(Derived { samples, readings, rejected, method: Method::Cautious, mean, variation: 0.0, kn: 0.0, characteristic: lowest })
}

/// 📐️ The independent samples of one investigation point from its `(depth, value)` readings inside a layer: `per_sounding` depth segments with the same reading count (at most one per reading), each averaged to its mean depth and mean value; one segment is the spatial average over the layer thickness.
pub fn independent_samples(investigation: &str, mut readings: Vec<(f64, f64)>, per_sounding: usize) -> Vec<Sample> {
    readings.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (n, k) = (readings.len(), per_sounding.clamp(1, readings.len().max(1)));
    (0..k)
        .filter_map(|i| {
            let segment = &readings[i * n / k..(i + 1) * n / k];
            let count = segment.len() as f64;
            (!segment.is_empty()).then(|| Sample { investigation: investigation.to_owned(), depth: segment.iter().map(|r| r.0).sum::<f64>() / count, value: segment.iter().map(|r| r.1).sum::<f64>() / count })
        })
        .collect()
}

/// 🎯️ Characteristic value of a layer parameter from the investigations: c_u from the CPT readings inside the layer, φ′ from its CPT and SPT readings; the statistics run over the independent samples per investigation point (`SAMPLES_PER_SOUNDING_ID`), not over the readings.
pub fn derive_layer(doc: &En1997Snapshot, layer: &SoilLayer, parameter: CharacteristicParameter) -> Option<Derived> {
    let per_sounding = semio_s_plugin_norm_compliance::ndp_number(SAMPLES_PER_SOUNDING_ID, doc.annex).max(1.0) as usize;
    let (mut samples, mut rejected, mut readings_inside, mut lowest) = (Vec::new(), 0, 0, f64::INFINITY);
    let used = |kind: InvestigationKind| match parameter {
        CharacteristicParameter::UndrainedStrength => kind == InvestigationKind::Cpt,
        CharacteristicParameter::FrictionAngle => kind != InvestigationKind::Borehole,
    };
    for investigation in &doc.investigations {
        let profile = match parameter {
            CharacteristicParameter::UndrainedStrength => cu_profile(doc, investigation),
            CharacteristicParameter::FrictionAngle => phi_profile(doc, investigation),
        };
        let readings = investigation.readings.iter().filter(|r| r.depth >= layer.depth_top && r.depth < layer.depth_bottom && used(investigation.kind)).count();
        let inside: Vec<(f64, f64)> = profile.into_iter().filter(|(z, _)| *z >= layer.depth_top && *z < layer.depth_bottom).collect();
        rejected += readings.saturating_sub(inside.len());
        readings_inside += inside.len();
        lowest = inside.iter().fold(lowest, |least, (_, value)| least.min(*value));
        samples.extend(independent_samples(&investigation.id, inside, per_sounding));
    }
    characteristic(samples, lowest, readings_inside, rejected)
}

/// 🧭️ The resolution of every typed basis row that asks for the derived value; rows naming an unknown layer are left to the integrity check.
pub fn resolutions(doc: &En1997Snapshot) -> Vec<Resolution> {
    doc.characteristic_bases
        .iter()
        .filter(|b| b.basis == ParameterBasis::Derived)
        .filter_map(|b| {
            let layer = doc.layers.iter().find(|l| l.id == b.layer_id)?;
            let declared = match b.parameter {
                CharacteristicParameter::UndrainedStrength => layer.cohesion_undrained,
                CharacteristicParameter::FrictionAngle => layer.phi_prime_deg,
            };
            Some(Resolution { layer_id: layer.id.clone(), parameter: b.parameter, declared, derived: derive_layer(doc, layer, b.parameter) })
        })
        .collect()
}

/// 🧱️ The document the checks run on: every layer parameter whose basis is `derived` carries the characteristic value from the investigations, or 0 (unknown, flagged by its own check) when nothing can be derived; declared parameters are never touched.
pub fn resolved_document(doc: &En1997Snapshot) -> Cow<'_, En1997Snapshot> {
    let resolved = resolutions(doc);
    if resolved.is_empty() {
        return Cow::Borrowed(doc);
    }
    let mut out = doc.clone();
    for r in &resolved {
        if let Some(layer) = out.layers.iter_mut().find(|l| l.id == r.layer_id) {
            match r.parameter {
                CharacteristicParameter::UndrainedStrength => layer.cohesion_undrained = r.value(),
                CharacteristicParameter::FrictionAngle => layer.phi_prime_deg = r.value(),
            }
        }
    }
    Cow::Owned(out)
}

/// 🔎️ Depth [m] below the ground reached by the deepest investigation point; the declared `investigationDepth` of the document only counts when no investigation point is recorded.
pub fn reached_depth(doc: &En1997Snapshot) -> f64 {
    if doc.investigations.is_empty() { doc.investigation_depth } else { doc.investigations.iter().map(|i| i.depth).fold(0.0, f64::max) }
}

fn parameter_path(layer: &SoilLayer, parameter: CharacteristicParameter) -> String {
    format!("layers[id={}].{}", layer.id, if parameter == CharacteristicParameter::UndrainedStrength { "cohesionUndrained" } else { "phiPrimeDeg" })
}

/// 🧮️ The check of one derived characteristic value: the number of independent samples (investigation points) with the method, mean, V_x, k_n and the value used by the checks. The standard states no least number, and the sample rule is not confirmed, so a derived value stays open; nothing to derive fails with a remedy to add readings (no silent fallback to the declared value).
pub fn characteristic_check(doc: &En1997Snapshot, layer: &SoilLayer, resolution: &Resolution) -> CheckResult {
    let (name_en, name_de, unit, scale) = match resolution.parameter {
        CharacteristicParameter::UndrainedStrength => ("c_u", "c_u", "kPa", 1000.0),
        CharacteristicParameter::FrictionAngle => ("φ′", "φ′", "°", 1.0),
    };
    let key = if resolution.parameter == CharacteristicParameter::UndrainedStrength { "cu" } else { "phi" };
    let subject = subject_entity(&layer.id, &parameter_path(layer, resolution.parameter), &format!("Layer {}", layer.id), &format!("Schicht {}", layer.id));
    let n = resolution.derived.as_ref().map_or(0, |d| d.samples.len());
    let least = min_samples();
    let (_, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| derive_layer(doc, layer, resolution.parameter));
    let (en, de) = match &resolution.derived {
        None => (format!("No CPT/SPT reading inside {:.1}…{:.1} m: no characteristic {name_en} can be derived and the checks use 0.", layer.depth_top, layer.depth_bottom), format!("Keine CPT/SPT-Messung in {}…{} m: kein charakteristischer Wert {name_de} ableitbar, die Nachweise rechnen mit 0.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.depth_top)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", layer.depth_bottom)))),
        Some(d) => {
            let (how_en, how_de) = if d.method == Method::Statistical {
                (format!("statistical X_m(1 − k_n V_x): X_m={:.2}, V_x={:.3}, k_n={:.3}", d.mean / scale, d.variation, d.kn), format!("statistisch X_m(1 − k_n V_x): X_m={}, V_x={}, k_n={}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", d.mean / scale)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.variation)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.kn))))
            } else {
                (format!("cautious estimate (lowest of {} reading(s), fewer than {least} independent samples for statistics)", d.readings), format!("vorsichtiger Schätzwert (kleinster von {} Wert(en), weniger als {least} unabhängige Stichproben für Statistik)", d.readings))
            };
            (
                format!("{name_en},k = {:.2} {unit} from {n} independent sample(s) (one per investigation point: the mean of its {} reading(s) inside the layer), {how_en}; declared {:.2} {unit}; {} reading(s) rejected; the sample rule is an unverified registry row.", d.characteristic / scale, d.readings, resolution.declared / scale, d.rejected),
                format!("{name_de},k = {} {unit} aus {n} unabhängigen Stichprobe(n) (eine je Aufschlusspunkt: das Mittel seiner {} Messwert(e) in der Schicht), {how_de}; angegeben {} {unit}; {} Messwert(e) verworfen; die Stichprobenregel ist eine ungeprüfte Registerzeile.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", d.characteristic / scale)), d.readings, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", resolution.declared / scale)), d.rejected),
            )
        }
    };
    let samples = Quantity::new(QuantityKind::Dimensionless, n as f64);
    let check = CheckResult::assess(
        format!("en1997.2.characteristic.{key}.{}", layer.id),
        "DIN EN 1997-1",
        ClauseId::new("EN 1997-1", "2", "2.4.5.2"),
        subject.clone(),
        loc(&format!("Characteristic {name_en} from investigations"), &format!("Charakteristischer Wert {name_de} aus Erkundungen")),
    );
    let check = if n == 0 { check.minimum(samples, Quantity::new(QuantityKind::Dimensionless, 1.0)) } else { check.informative(samples).status(CheckStatus::UnverifiedBasis) };
    let mut check = check
    .annex(doc.annex)
    .ndps(&rows)
    .explanation(loc(&en, &de));
    if n < least {
        check = check.remedy(Remedy::advisory(
            subject,
            loc(&format!("Add CPT/SPT investigation points that reach layer {} or declare the parameter on the layer.", layer.id), &format!("CPT/SPT-Aufschlusspunkte in Schicht {} ergänzen oder den Parameter auf der Schicht angeben.", layer.id)),
        ));
    }
    layer_owner(layer, doc.annex).resting_on(check, if n == 0 { f64::INFINITY } else { 0.0 }, &unusable_readings(doc, layer, resolution.parameter)).build()
}

/// 🪪️ The document row of a soil layer.
pub fn layer_owner(layer: &SoilLayer, annex: AnnexChoice) -> missing_inputs::Owner<'_> {
    missing_inputs::Owner { collection: "layers", id: &layer.id, en: format!("Layer {}", layer.id), de: format!("Schicht {}", layer.id), annex }
}

/// 🕳️ The readings inside a layer that give no value of `parameter` and drop out of its profile: a value of 0, or a cone resistance at or below the overburden.
pub fn unusable_readings(doc: &En1997Snapshot, layer: &SoilLayer, parameter: CharacteristicParameter) -> Vec<missing_inputs::Need> {
    let undrained = parameter == CharacteristicParameter::UndrainedStrength;
    let used = |kind: InvestigationKind| kind == InvestigationKind::Cpt || (kind == InvestigationKind::Spt && !undrained);
    let usable = |depth: f64, measurement: f64| match undrained {
        true => measurement > total_stress_pa(&doc.layers, doc.groundwater_level, doc.annex, depth),
        false => measurement > 0.0 && effective_stress_pa(&doc.layers, doc.groundwater_level, depth) > 0.0,
    };
    doc.investigations
        .iter()
        .filter(|investigation| used(investigation.kind))
        .flat_map(|investigation| investigation.readings.iter().map(move |reading| (investigation, reading)))
        .filter(|(_, reading)| (layer.depth_top..layer.depth_bottom).contains(&reading.depth) && !usable(reading.depth, reading.measurement))
        .map(|(investigation, reading)| missing_inputs::Need {
            path: format!("investigations[id={}].readings[id={}].measurement", investigation.id, reading.id),
            en: "usable reading of the sounding",
            de: "brauchbarer Messwert der Sondierung",
            given: false,
        })
        .collect()
}

/// 🔎️ A declared φ′ that nothing in the document supports: the layer has neither q_c nor N and no usable sounding (EN 1997-1 2.4.5.2); `None` with any of them or with a derived basis.
pub fn unsupported_friction(doc: &En1997Snapshot, layer: &SoilLayer) -> Option<CheckResult> {
    let friction = CharacteristicParameter::FrictionAngle;
    let declared = doc.layers.iter().find(|l| l.id == layer.id)?;
    let derived = doc.characteristic_bases.iter().any(|b| b.layer_id == layer.id && b.parameter == friction && b.basis == ParameterBasis::Derived);
    if derived || declared.phi_prime_deg <= 0.0 || declared.cpt_qc > 0.0 || declared.spt_n > 0.0 || derive_layer(doc, layer, friction).is_some() {
        return None;
    }
    let owner = layer_owner(layer, doc.annex);
    let row = missing_inputs::Verification {
        id: format!("en1997.2.phi.derived.{}", layer.id),
        part: "DIN EN 1997-1".into(),
        clause: ClauseId::new("EN 1997-1", "2", "2.4.5.2"),
        title: loc("Characteristic φ′ vs investigation (EN 1997-1 §2.4.5.2)", "Charakteristischer φ′ vs Erkundung (EN 1997-1 §2.4.5.2)"),
    };
    owner.missing(row, CheckStatus::UnverifiedBasis, &[owner.need("cptQc", "cone resistance q_c, blow count N or a sounding in the layer that supports φ′", "Spitzenwiderstand q_c, Schlagzahl N oder Sondierung in der Schicht als Beleg für φ′", false)])
}

/// ⚖️ A declared strength of a layer that has soundings: it stays at or below the characteristic value they give (EN 1997-1 2.4.5.2), so that an entry never hides what was measured; `None` with a derived basis, without readings in the layer or without a declared value.
pub fn declared_check(doc: &En1997Snapshot, layer: &SoilLayer, parameter: CharacteristicParameter) -> Option<CheckResult> {
    if doc.characteristic_bases.iter().any(|b| b.layer_id == layer.id && b.parameter == parameter && b.basis == ParameterBasis::Derived) {
        return None;
    }
    let (key, name, unit, kind, scale, declared) = match parameter {
        CharacteristicParameter::UndrainedStrength => ("cu", "c_u", "kPa", QuantityKind::Pressure, 1000.0, doc.layers.iter().find(|l| l.id == layer.id)?.cohesion_undrained),
        CharacteristicParameter::FrictionAngle => ("phi", "φ′", "°", QuantityKind::Dimensionless, 1.0, doc.layers.iter().find(|l| l.id == layer.id)?.phi_prime_deg),
    };
    if declared <= 0.0 {
        return None;
    }
    let title = loc(&format!("Declared {name} against the soundings"), &format!("Angegebener Wert {name} gegen die Sondierungen"));
    let (owner, unusable) = (layer_owner(layer, doc.annex), unusable_readings(doc, layer, parameter));
    let (derived, rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| derive_layer(doc, layer, parameter));
    let Some(derived) = derived else {
        let row = missing_inputs::Verification { id: format!("en1997.2.declared.{key}.{}", layer.id), part: "DIN EN 1997-1".into(), clause: ClauseId::new("EN 1997-1", "2", "2.4.5.2"), title };
        return owner.missing(row, CheckStatus::UnverifiedBasis, &unusable);
    };
    let (bound, n) = (derived.characteristic, derived.samples.len());
    let subject = subject_entity(&layer.id, &parameter_path(layer, parameter), &format!("Layer {}", layer.id), &format!("Schicht {}", layer.id));
    let mut check = CheckResult::assess(
        format!("en1997.2.declared.{key}.{}", layer.id),
        "DIN EN 1997-1",
        ClauseId::new("EN 1997-1", "2", "2.4.5.2"),
        subject.clone(),
        title,
    )
    .utilization(Quantity::new(kind, declared), Quantity::new(kind, bound))
    .annex(doc.annex)
    .ndps(&rows)
    .explanation(loc(
        &format!("Declared {name} = {:.2} {unit}; the soundings give {name},k = {:.2} {unit} from {n} investigation point(s).", declared / scale, bound / scale),
        &format!("Angegeben {name} = {} {unit}; die Sondierungen ergeben {name},k = {} {unit} aus {n} Aufschlusspunkt(en).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", declared / scale)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", bound / scale))),
    ));
    if declared > bound {
        check = check.remedy(Remedy::at_most(
            subject,
            Quantity::new(kind, declared),
            Quantity::new(kind, bound),
            loc(&format!("Lower the declared {name} to at most {:.2} {unit} or use the value derived from the soundings.", bound / scale), &format!("Den angegebenen Wert {name} auf höchstens {} {unit} senken oder den aus den Sondierungen abgeleiteten Wert verwenden.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", bound / scale)))),
        ));
    }
    Some(owner.resting_on(check, declared / bound, &unusable).build())
}

/// 🧮️ The checks of the strengths of one layer against the soundings: the derivation for every typed basis row that asks for it, the comparison for a declared value.
pub fn layer_checks(declared: &En1997Snapshot, layer: &SoilLayer) -> Vec<CheckResult> {
    let derivations = resolutions(declared).into_iter().filter(|r| r.layer_id == layer.id).map(|r| characteristic_check(declared, layer, &r));
    let comparisons = [CharacteristicParameter::FrictionAngle, CharacteristicParameter::UndrainedStrength].into_iter().filter_map(|parameter| declared_check(declared, layer, parameter));
    derivations.chain(comparisons).collect()
}

/// 🧱️ Integrity of the typed bases: a row names an existing layer and each (layer, parameter) pair has one row, so no basis is ambiguous.
pub fn push_integrity(report: &mut CheckReport, doc: &En1997Snapshot) {
    for (index, basis) in doc.characteristic_bases.iter().enumerate() {
        let unknown = !doc.layers.iter().any(|l| l.id == basis.layer_id);
        let repeated = doc.characteristic_bases.iter().take(index).any(|b| b.layer_id == basis.layer_id && b.parameter == basis.parameter);
        if !unknown && !repeated {
            continue;
        }
        let subject = subject_entity(&basis.id, &format!("characteristicBases[id={}].layerId", basis.id), "Characteristic value basis", "Grundlage des charakteristischen Werts");
        let (en, de) = if unknown { (format!("Layer '{}' does not exist.", basis.layer_id), format!("Schicht '{}' existiert nicht.", basis.layer_id)) } else { (format!("Layer '{}' has a second basis for the same parameter.", basis.layer_id), format!("Schicht '{}' hat eine zweite Grundlage für denselben Parameter.", basis.layer_id)) };
        report.push(
            CheckResult::assess(format!("en1997.integrity.basis.{}", basis.id), "EN 1997 integrity", ClauseId::new("EN 1997-1", "1", "1.5"), subject.clone(), loc("Unambiguous characteristic value basis", "Eindeutige Grundlage des charakteristischen Werts"))
                .annex(doc.annex)
                .explanation(loc(&en, &de))
                .status(CheckStatus::Fail)
                .remedy(Remedy::one_of(subject, doc.layers.iter().map(|l| l.id.clone()).collect(), loc("Point the basis at an existing layer and keep one row per parameter.", "Die Grundlage auf eine vorhandene Schicht richten und je Parameter eine Zeile behalten.")))
                .build(),
        );
    }
}
