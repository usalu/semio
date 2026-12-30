//! 🧾️ Input bounds of the building: JSON decoding and the mutations refuse a value outside the snapshot schema, but the text, binary and SQLite readers keep every number, so the report names what is out of range.

use super::*;

/// 📏️ One bounded number of the document: the schema definition and field that bound it, its limits, value, path and check key.
pub struct InputBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub lowest: f64,
    pub above_lowest: bool,
    pub highest: Option<f64>,
    pub value: f64,
    pub path: String,
    pub entity: String,
    pub key: String,
}

impl InputBound {
    fn violated(&self) -> bool {
        !self.value.is_finite() || self.value < self.lowest || (self.above_lowest && self.value == self.lowest) || self.highest.is_some_and(|highest| self.value > highest)
    }

    fn range(&self) -> LocalizedCopy {
        let (from_en, from_de) = if self.above_lowest { ("above", "über") } else { ("at least", "mindestens") };
        let (to_en, to_de) = self.highest.map_or_else(Default::default, |highest| (format!(" and at most {highest}"), format!(" und höchstens {}", semio_s_plugin_norm_compliance::german_number(highest))));
        copy(&format!("{from_en} {}{to_en}", self.lowest), &format!("{from_de} {}{to_de}", semio_s_plugin_norm_compliance::german_number(self.lowest)))
    }
}

type Bound = (&'static str, f64, bool, Option<f64>, f64);

fn above_zero(field: &'static str, highest: Option<f64>, value: f64) -> Bound {
    (field, 0.0, true, highest, value)
}

fn within(field: &'static str, lowest: f64, highest: f64, value: f64) -> Bound {
    (field, lowest, false, Some(highest), value)
}

fn not_negative(field: &'static str, value: f64) -> Bound {
    (field, 0.0, false, None, value)
}

/// 🗂️ Every bounded number of the document; `dwellingCount` is left to its unsigned type.
pub fn input_bounds(doc: &Din18599Snapshot) -> Vec<InputBound> {
    let mut out = Vec::new();
    let mut add = |definition: &'static str, path: &str, entity: &str, key: &str, bounds: Vec<Bound>| {
        out.extend(bounds.into_iter().map(|(field, lowest, above_lowest, highest, value)| InputBound {
            definition, field, lowest, above_lowest, highest, value, path: format!("{path}{field}"), entity: entity.into(), key: format!("{field}{key}"),
        }));
    };
    add("", "", "", "", vec![above_zero("netFloorAreaM2", None, doc.net_floor_area_m2), above_zero("heatedVolumeM3", None, doc.heated_volume_m3), above_zero("gegQpFactor", None, doc.geg_qp_factor), not_negative("deltaUWbWM2k", doc.delta_u_wb_w_m2k)]);
    for (month, (temperature, irradiance)) in doc.climate.theta_e_c.iter().zip(&doc.climate.g_h_w_m2).enumerate() {
        let ((coldest, warmest), (darkest, brightest)) = (semio_s_artifact_norm_din18599_model::OUTDOOR_TEMPERATURE_LIMITS_C, semio_s_artifact_norm_din18599_model::HORIZONTAL_IRRADIANCE_LIMITS_W_M2);
        add("MonthlyClimate", "climate.", "", &format!(".month.{}", month + 1), vec![within("thetaEC", coldest, warmest, *temperature), within("gHWM2", darkest, brightest, *irradiance)]);
    }
    for z in &doc.zones {
        add("ThermalZone", &format!("zones[id={}].", z.id), &z.id, &format!(".zones.{}", z.id), vec![
            above_zero("areaM2", Some(1e6), z.area_m2),
            above_zero("volumeM3", Some(1e7), z.volume_m3),
            within("thetaIHeatC", 10.0, 30.0, z.theta_i_heat_c),
            within("thetaICoolC", 18.0, 35.0, z.theta_i_cool_c),
            within("occupants", 0.0, 10_000.0, f64::from(z.occupants)),
            within("internalGainsWM2", 0.0, 100.0, z.internal_gains_w_m2),
            within("lightingPowerWM2", 0.0, 100.0, z.lighting_power_w_m2),
            within("cWirkWhM2k", 0.0, 1000.0, z.c_wirk_wh_m2k),
        ]);
    }
    for e in &doc.elements {
        let mut bounds = vec![
            above_zero("areaM2", Some(1e5), e.area_m2),
            not_negative("uValueWM2k", e.u_value_w_m2k),
            within("orientationDeg", 0.0, 360.0, e.orientation_deg),
            within("tiltDeg", 0.0, 180.0, e.tilt_deg),
            within("gValue", 0.0, 1.0, e.g_value),
            within("fc", 0.0, 1.0, e.fc),
        ];
        bounds.extend(e.transparent_area_ratio.map(|ratio| within("transparentAreaRatio", 0.0, 1.0, ratio)));
        add("EnvelopeElement", &format!("elements[id={}].", e.id), &e.id, &format!(".elements.{}", e.id), bounds);
    }
    if let Some(e) = &doc.air_treatment_evidence {
        add("AirTreatmentEvidence", "airTreatmentEvidence.", "", "", vec![not_negative("indicatorKwhPerM3H", e.indicator_kwh_per_m3_h), not_negative("airflowM3H", e.airflow_m3_h)]);
    }
    out
}

/// 🚫️ Fails every number outside its bounds and names the field.
pub(super) fn check_input_bounds(doc: &Din18599Snapshot, report: &mut CheckReport, annex: AnnexChoice) {
    for bound in input_bounds(doc).into_iter().filter(InputBound::violated) {
        let (field, value, range) = (bound.field, bound.value, bound.range());
        let label = copy(&format!("Input {field}"), &format!("Eingabe {field}"));
        let subject = SubjectRef::new(bound.entity.as_str(), bound.path.as_str(), label.clone());
        report.push(
            CheckResult::assess(format!("din18599.input.{}", bound.key), "DIN V 18599-2:2018-09", ClauseId::new("DIN V 18599-2:2018-09", "2", "5"), subject.clone(), label)
                .annex(annex)
                .evidence_only(CheckStatus::Fail)
                .explanation(copy(
                    &format!("{field} = {value} must be {}. Results that use it are not valid.", range.en),
                    &format!("{field} = {} muss {} sein. Ergebnisse, die den Wert verwenden, sind nicht gültig.", semio_s_plugin_norm_compliance::german_number(value), range.de),
                ))
                .remedy(Remedy::advisory(subject, copy(&format!("Enter {field} {}.", range.en), &format!("{field} {} eingeben.", range.de))))
                .build(),
        );
    }
}
