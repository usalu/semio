//! 📊️ DIN 4108-4 of the compliance checks: the design thermal conductivity tables and the catalogue checks. See [`super`].

//#region 🔖️ComplianceHelpers
// #region 🔖️Part4
use crate::*;
use semio_s_plugin_norm_compliance::{ndp_common, record_ndp_reads};

/// 📊️ Catalogue materials with a design thermal conductivity λ [W/(m·K)] of DIN 4108-4 Table 1 in the registry.
pub const DESIGN_LAMBDA_MATERIALS: &[&str] = &[
    "mineral_wool",
    "glass_wool",
    "rock_wool",
    "eps",
    "eps_w",
    "xps",
    "pu",
    "pir",
    "brick",
    "masonry",
    "concrete",
    "gypsum_plaster",
    "gypsum",
    "mineral_render",
    "screed",
    "pe_foil",
    "timber",
    "wood",
    "softwood",
    "osb",
    "aerated_concrete",
    "lime_sandstone",
];

/// 📊️ DIN 4108-4 design λ for a catalogue material id.
pub fn design_lambda(material_id: &str) -> Option<f64> {
    DESIGN_LAMBDA_MATERIALS.contains(&material_id).then(|| ndp_common(&format!("ndp.din4108-4.lambda.{}", material_id.replace('_', "-"))))
}

/// 📊️ Catalogue material ids for referential integrity remedies.
pub fn design_lambda_material_ids() -> Vec<String> {
    DESIGN_LAMBDA_MATERIALS.iter().map(|id| (*id).to_string()).collect()
}

/// 📉️ Why a λ below the tabulated design value proves nothing: every resistance of the element grows with it, so it needs the evidence of the product.
fn below_the_table(lambda: f64, limit: f64, material: &LocalizedCopy) -> LocalizedCopy {
    loc(
        &format!("λ = {lambda:.3} W/(m·K) is below the tabulated {limit:.3} for '{}'. A lower value makes every resistance of this element more favourable and needs the design value of the product, so this layer is not verified.", material.en),
        &format!("λ = {} W/(m·K) liegt unter dem Tabellenwert {} für '{}'. Ein kleinerer Wert macht jeden Widerstand dieses Bauteils günstiger und erfordert den Bemessungswert des Produkts, daher ist diese Schicht nicht nachgewiesen.", semio_s_plugin_norm_compliance::german_number(format_args!("{lambda:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.3}")), material.de),
    )
}

/// ✅️ Declared λ of each layer against the DIN 4108-4 design value: a greater one fails, a smaller one stays open until the product proves it.
pub fn check_design_lambda(element: &EnvelopeElement, layer_index: usize) -> CheckResult {
    let layer = &element.layers[layer_index];
    let subject = SubjectRef::new(
        &element.id,
        layer_field_path(&element.id, &layer.id, "lambda"),
        loc(&format!("Layer {}", layer.id), &format!("Schicht {}", layer.id)),
    );
    if let Some(gap) = layer_lambda_gap(element, layer) {
        return gap.check(format!("din4108-4.lambda.{}.{}", element.id, layer.id), "DIN 4108-4", ClauseId::new("DIN 4108-4", "Table 1", "λ"), loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"));
    }
    let material = choices::label(choices::MATERIAL, &layer.material_id);
    let (limit, rows) = record_ndp_reads(|| design_lambda(&layer.material_id));
    let Some(limit) = limit else {
        return CheckResult::assess(
            format!("din4108-4.lambda.{}.{}", element.id, layer.id),
            "DIN 4108-4",
            ClauseId::new("DIN 4108-4", "Table 1", "λ"),
            subject,
            loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"),
        )
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(loc(
            &format!("The design value is missing: material '{}' has no DIN 4108-4 row in this catalogue. λ = {:.3} W/(m·K) is not verified.", material.en, layer.lambda),
            &format!("Der Bemessungswert fehlt: Werkstoff '{}' ist in diesem Katalog nicht tabelliert. λ = {} W/(m·K) ist nicht nachgewiesen.", material.de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", layer.lambda))),
        ))
        .annex(AnnexChoice::De)
        .build();
    };
    if layer.lambda < limit {
        return CheckResult::assess(
            format!("din4108-4.lambda.{}.{}", element.id, layer.id),
            "DIN 4108-4",
            ClauseId::new("DIN 4108-4", "Table 1", "λ"),
            subject,
            loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"),
        )
        .informative(Quantity::new(QuantityKind::ThermalConductivity, layer.lambda))
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(below_the_table(layer.lambda, limit, &material))
        .annex(AnnexChoice::De)
        .ndps(&rows)
        .build();
    }
    let mut builder = CheckResult::assess(
        format!("din4108-4.lambda.{}.{}", element.id, layer.id),
        "DIN 4108-4",
        ClauseId::new("DIN 4108-4", "Table 1", "λ"),
        subject.clone(),
        loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"),
    )
    .utilization(
        Quantity::new(QuantityKind::ThermalConductivity, layer.lambda),
        Quantity::new(QuantityKind::ThermalConductivity, limit),
    )
    .annex(AnnexChoice::De)
    .ndps(&rows)
    .explanation(loc(
        &format!("λ = {:.3} W/(m·K) vs λ_design = {:.3} for '{}'.", layer.lambda, limit, material.en),
        &format!("λ = {} W/(m·K) gegenüber λ_Bemessung = {} für '{}'.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", layer.lambda)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", limit)), material.de),
    ));
    if layer.lambda > limit {
        builder = builder.remedy(Remedy::at_most(
            subject,
            Quantity::new(QuantityKind::ThermalConductivity, layer.lambda),
            Quantity::new(QuantityKind::ThermalConductivity, limit),
            loc(
                &format!("Reduce declared λ of '{}' from {:.3} to ≤ {:.3} W/(m·K) or choose another material.", layer.id, layer.lambda, limit),
                &format!("Deklariertes λ von '{}' von {} auf ≤ {} W/(m·K) senken oder einen anderen Werkstoff wählen.", layer.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", layer.lambda)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", limit))),
            ),
        ));
    }
    builder.build()
}

/// ✅️ DIN 4108-4 λ for one inhomogeneous segment (ISO 6946 §6.7 / DIN 4108-4 Table 1).
pub fn check_segment_design_lambda(element: &EnvelopeElement, layer_index: usize, segment_index: usize) -> CheckResult {
    let layer = &element.layers[layer_index];
    let seg = &layer.segments[segment_index];
    let subject = SubjectRef::new(
        &seg.id,
        format!("elements[id={}].layers[id={}].segments[id={}].lambda", element.id, layer.id, seg.id),
        loc(&format!("Segment {}", seg.id), &format!("Abschnitt {}", seg.id)),
    );
    if let Some(gap) = segment_lambda_gap(element, layer, seg) {
        return gap.check(format!("din4108-4.lambda.{}.{}.{}", element.id, layer.id, seg.id), "DIN 4108-4", ClauseId::new("DIN 4108-4", "Table 1", "λ"), loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"));
    }
    let material = choices::label(choices::MATERIAL, &seg.material_id);
    let (limit, rows) = record_ndp_reads(|| design_lambda(&seg.material_id));
    let Some(limit) = limit else {
        return CheckResult::assess(
            format!("din4108-4.lambda.{}.{}.{}", element.id, layer.id, seg.id),
            "DIN 4108-4",
            ClauseId::new("DIN 4108-4", "Table 1", "λ"),
            subject,
            loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"),
        )
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(loc(
            &format!("The design value is missing: segment material '{}' has no DIN 4108-4 row in this catalogue. λ = {:.3} W/(m·K) is not verified.", material.en, seg.lambda),
            &format!("Der Bemessungswert fehlt: Abschnittswerkstoff '{}' ist in diesem Katalog nicht tabelliert. λ = {} W/(m·K) ist nicht nachgewiesen.", material.de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", seg.lambda))),
        ))
        .annex(AnnexChoice::De)
        .build();
    };
    if seg.lambda < limit {
        return CheckResult::assess(
            format!("din4108-4.lambda.{}.{}.{}", element.id, layer.id, seg.id),
            "DIN 4108-4",
            ClauseId::new("DIN 4108-4", "Table 1", "λ"),
            subject,
            loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"),
        )
        .informative(Quantity::new(QuantityKind::ThermalConductivity, seg.lambda))
        .status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        .explanation(below_the_table(seg.lambda, limit, &material))
        .annex(AnnexChoice::De)
        .ndps(&rows)
        .build();
    }
    let mut builder = CheckResult::assess(
        format!("din4108-4.lambda.{}.{}.{}", element.id, layer.id, seg.id),
        "DIN 4108-4",
        ClauseId::new("DIN 4108-4", "Table 1", "λ"),
        subject.clone(),
        loc("Design thermal conductivity", "Bemessungswärmeleitfähigkeit"),
    )
    .utilization(
        Quantity::new(QuantityKind::ThermalConductivity, seg.lambda),
        Quantity::new(QuantityKind::ThermalConductivity, limit),
    )
    .annex(AnnexChoice::De)
    .ndps(&rows)
    .explanation(loc(
        &format!("Segment λ = {:.3} vs λ_design = {:.3} for '{}' (ρ={:.0}, μ={:.1}).", seg.lambda, limit, material.en, seg.density, seg.mu),
        &format!("Abschnitt λ = {} gegenüber λ_design = {} für '{}' (ρ={:.0}, μ={}).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", seg.lambda)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", limit)), material.de, seg.density, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", seg.mu))),
    ));
    if seg.lambda > limit {
        builder = builder.remedy(Remedy::at_most(
            subject,
            Quantity::new(QuantityKind::ThermalConductivity, seg.lambda),
            Quantity::new(QuantityKind::ThermalConductivity, limit),
            loc(
                &format!("Reduce segment λ of '{}' from {:.3} to ≤ {:.3} W/(m·K).", seg.id, seg.lambda, limit),
                &format!("Abschnitts-λ von '{}' von {} auf ≤ {} W/(m·K) senken.", seg.id, semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", seg.lambda)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", limit))),
            ),
        ));
    }
    builder.build()
}
// #endregion 🔖️Part4
//#endregion 🔖️ComplianceHelpers
