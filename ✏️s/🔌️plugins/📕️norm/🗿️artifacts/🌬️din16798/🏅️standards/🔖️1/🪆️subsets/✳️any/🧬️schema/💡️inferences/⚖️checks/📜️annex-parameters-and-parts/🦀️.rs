//! 📜️ DIN EN 16798 annex parameters and the clause modules of parts 1, 3, 5-1, 7 and 17.

use super::*;

pub mod annex_params {
    use crate::*;
    pub struct AnnexParams {
        pub choice: AnnexChoice,
    }
    impl AnnexParams {
        pub fn en() -> Self {
            Self { choice: AnnexChoice::En }
        }
        pub fn de() -> Self {
            Self { choice: AnnexChoice::De }
        }
        pub fn for_choice(choice: AnnexChoice) -> Self {
            match choice { AnnexChoice::En => Self::en(), AnnexChoice::De => Self::de() }
        }
    }
}

pub mod part_1 {
    pub use crate::{ComfortCategory, PollutionClass};

    use crate::*;
    use semio_s_plugin_norm_compliance::{ndp_cell, ndp_cell_common, ndp_common};

    pub fn pmv_limit(cat: ComfortCategory) -> f64 {
        ndp_cell_common("ndp.en16798-1.pmv", &[cat.key()])
    }
    pub fn ppd_limit(cat: ComfortCategory) -> f64 {
        ndp_cell_common("ndp.en16798-1.ppd", &[cat.key()])
    }
    /// 🌡️ Editable occupied-zone design references from Tables B.2 and NA.3: winter heating minimum and summer cooling maximum.
    pub fn seasonal_design_temperatures(annex: AnnexChoice, usage: OccupancyType, cat: ComfortCategory) -> Option<(f64, f64)> {
        match (usage, annex) {
            (OccupancyType::Office | OccupancyType::Meeting | OccupancyType::Classroom, _) => Some(design_temperatures(annex, "office", cat)),
            (OccupancyType::Residential, AnnexChoice::En) => Some(design_temperatures(annex, "dwelling", cat)),
            _ => None,
        }
    }

    fn design_temperatures(annex: AnnexChoice, room: &str, cat: ComfortCategory) -> (f64, f64) {
        let limit = |season| ndp_cell("ndp.en16798-1.top", &[room, cat.key(), season], annex);
        (limit("winter-min"), limit("summer-max"))
    }

    /// 🏠️ Resolves the NA.1 dwelling-unit scope before applying the NA.3 category II living-space references.
    pub fn seasonal_design_temperatures_for_zone(annex: AnnexChoice, zone: &semio_s_artifact_norm_din16798_model::ZoneDocument, cat: ComfortCategory) -> Option<(f64, f64)> {
        let usage = parse_usage(&zone.usage_type);
        if annex == AnnexChoice::De && usage == OccupancyType::Residential {
            use semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation as Operation;
            let unit = zone.unoccupied_ventilation.as_ref()?;
            if !matches!(unit.operation, Operation::ResidentialReduced | Operation::ResidentialShutdown)
                || !unit.assessed_area_m2.is_finite() || unit.assessed_area_m2 <= 250.0
                || !matches!(zone.usage_type.as_str(), "residential_living" | "residential_bedroom")
                || !matches!(zone.comfort_model.trim(), "fixed_hvac" | "fixed_hvac_seasonal_operating")
                || !zone.metabolic_rate_met.is_finite() || (zone.metabolic_rate_met - 1.2).abs() > 1e-9
                || !zone.air_speed_m_s.is_finite() || !(0.0..0.1).contains(&zone.air_speed_m_s)
                || !zone.clothing_clo.is_finite() || (zone.clothing_clo - 0.5).abs() > 1e-9
                || !matches!(zone.comfort_category.trim(), "II" | "ii" | "2") || cat != ComfortCategory::II { return None; }
            return Some(design_temperatures(annex, "dwelling", cat));
        }
        seasonal_design_temperatures(annex, usage, cat)
    }

    /// 🌀️ Returns only tabulated NA.5 fan corrections for a documented personally controlled office fan.
    pub fn personal_fan_temperature_correction(annex: AnnexChoice, zone: &semio_s_artifact_norm_din16798_model::ZoneDocument) -> Option<f64> {
        if annex != AnnexChoice::De || zone.usage_type.trim() != "office"
            || !matches!(zone.comfort_category.trim(), "II" | "ii" | "2")
            || zone.comfort_model.trim() != "fixed_hvac_personal_fan"
            || !zone.t_op_summer_c.is_finite() || zone.t_op_summer_c <= 26.0
            || !zone.metabolic_rate_met.is_finite() || (zone.metabolic_rate_met - 1.2).abs() > 1e-9
            || !zone.clothing_clo.is_finite() || !(0.3..=1.0).contains(&zone.clothing_clo)
            || !zone.air_speed_m_s.is_finite() { return None; }
        [(0.6_f64, "speed-0-6"), (0.9, "speed-0-9"), (1.2, "speed-1-2")].into_iter().find(|(speed, _)| (zone.air_speed_m_s - speed).abs() <= 1e-9)
            .map(|(_, column)| ndp_cell("ndp.en16798-1.fan-correction", &[column], annex))
    }

    /// 💧 Installed humidity-control design references from Tables B.16 and NA.10.
    pub fn humidity_band(annex: AnnexChoice, cat: ComfortCategory) -> Option<(f64, f64)> {
        let limit = |bound| ndp_cell("ndp.en16798-1.humidity", &[cat.key(), bound], annex);
        (cat != ComfortCategory::IV).then(|| (limit("humidify-min"), limit("dehumidify-max")))
    }
    /// 🫧 Standard design CO₂ concentration above outdoor air [ppm], Table B.9 or NA.9.
    pub fn co2_above_outdoor_ppm(annex: AnnexChoice, cat: ComfortCategory) -> f64 {
        ndp_cell("ndp.en16798-1.co2", &[cat.key()], annex)
    }
    /// 💡 Maintained illuminance for the modelled office, meeting and teaching tasks.
    pub fn illuminance_min_lx(usage: OccupancyType) -> Option<f64> {
        match usage {
            OccupancyType::Office | OccupancyType::Meeting | OccupancyType::Classroom => Some(ndp_common("ndp.en16798-1.illuminance.task-min")),
            _ => None,
        }
    }

    /// 🔊 Equipment sound level in the modelled room under Table B.20 or NA.11.
    pub fn acoustic_limit_db(annex: AnnexChoice, usage: OccupancyType, cat: ComfortCategory) -> Option<f64> {
        let room = match usage {
            OccupancyType::Office => "office",
            OccupancyType::Residential => "dwelling",
            OccupancyType::Meeting => "meeting",
            OccupancyType::Classroom => "classroom",
            OccupancyType::Retail => "retail",
            OccupancyType::Corridor => "corridor",
            OccupancyType::Kitchen => "kitchen",
        };
        (cat != ComfortCategory::IV).then(|| ndp_cell("ndp.en16798-1.noise", &[room, cat.key()], annex))
    }

    /// 🛏️ Equipment sound level in the room a document names; a bedroom has its own rows, an unnamed dwelling is compared with the living room.
    pub fn acoustic_limit_for_room(annex: AnnexChoice, usage_type: &str, cat: ComfortCategory) -> Option<f64> {
        if residential_room(usage_type) != Some("bedroom") {
            return acoustic_limit_db(annex, parse_usage(usage_type), cat);
        }
        (cat != ComfortCategory::IV).then(|| ndp_cell("ndp.en16798-1.noise.bedroom", &[cat.key()], annex))
    }

    fn adaptive(key: &str) -> f64 { ndp_cell("ndp.en16798-1.adaptive", &[key], AnnexChoice::En) }

    /// 📈️ The running-mean outdoor temperatures Figure B.1 lies strictly between.
    pub fn adaptive_running_mean_range_c() -> (f64, f64) { (adaptive("running-mean-min"), adaptive("running-mean-max")) }

    pub fn adaptive_comfort_temperature_c(theta_rm_c: f64) -> f64 { adaptive("slope") * theta_rm_c + adaptive("intercept") }

    /// 📈️ Figure B.1 adaptive lower and upper operative design limits for the valid running-mean temperature range.
    pub fn adaptive_operative_bounds(theta_rm_c: f64, cat: ComfortCategory) -> Option<(f64, f64)> {
        let (min, max) = adaptive_running_mean_range_c();
        if !(min < theta_rm_c && theta_rm_c < max) || cat == ComfortCategory::IV {
            return None;
        }
        let offset = |side| ndp_cell("ndp.en16798-1.adaptive", &[cat.key(), side], AnnexChoice::En);
        let centre = adaptive_comfort_temperature_c(theta_rm_c);
        Some((centre - offset("lower"), centre + offset("upper")))
    }

    /// 😌️ ISO 7730:2005 Annex D predicted mean vote: the fixed-point iteration of the clothing surface temperature, `t_a = t_r = t_op`, no external work; `rh_percent` in %, `air_speed_m_s` in m/s, `metabolic_rate_met` in met and `clothing_clo` in clo; NaN when the inputs give no finite vote or the clothing temperature does not settle within 150 steps.
    pub fn pmv_iso7730(t_op_c: f64, rh_percent: f64, air_speed_m_s: f64, metabolic_rate_met: f64, clothing_clo: f64) -> f64 {
        pmv_iso7730_converged(t_op_c, rh_percent, air_speed_m_s, metabolic_rate_met, clothing_clo, 0.00015, 150)
    }

    /// 🌡️ The ISO 7730 PMV with the clothing-temperature iteration run to `tolerance` (the published listing stops at 0.00015; the inversion needs the smooth, fully converged function so that its root does not depend on where the iteration happened to stop).
    fn pmv_iso7730_converged(t_op_c: f64, rh_percent: f64, air_speed_m_s: f64, metabolic_rate_met: f64, clothing_clo: f64, tolerance: f64, iterations: usize) -> f64 {
        let (t_a, t_r) = (t_op_c, t_op_c);
        let p_a = vapour_pressure_pa(t_a, rh_percent.clamp(0.0, 100.0));
        let i_cl = 0.155 * clothing_clo.max(0.0);
        let m = metabolic_rate_met * 58.15;
        let f_cl = if i_cl <= 0.078 { 1.0 + 1.29 * i_cl } else { 1.05 + 0.645 * i_cl };
        let h_cf = 12.1 * air_speed_m_s.max(0.0).sqrt();
        let (t_aa, t_ra) = (t_a + 273.0, t_r + 273.0);
        let p1 = i_cl * f_cl;
        let (p2, p3, p4) = (p1 * 3.96, p1 * 100.0, p1 * t_aa);
        let p5 = 308.7 - 0.028 * m + p2 * (t_ra / 100.0).powi(4);
        let mut x_n = (t_aa + (35.5 - t_a) / (3.5 * i_cl + 0.1)) / 100.0;
        let mut x_f = x_n * 2.0;
        let mut h_c = h_cf;
        for _ in 0..iterations {
            if (x_n - x_f).abs() <= tolerance {
                break;
            }
            x_f = (x_f + x_n) / 2.0;
            h_c = (2.38 * (100.0 * x_f - t_aa).abs().powf(0.25)).max(h_cf);
            x_n = (p5 + p4 * h_c - p2 * x_f.powi(4)) / (100.0 + p3 * h_c);
        }
        let settled = (x_n - x_f).abs() <= tolerance;
        if !settled {
            return f64::NAN;
        }
        let t_cl = 100.0 * x_n - 273.0;
        let hl1 = 3.05e-3 * (5733.0 - 6.99 * m - p_a);
        let hl2 = if m > 58.15 { 0.42 * (m - 58.15) } else { 0.0 };
        let hl3 = 1.7e-5 * m * (5867.0 - p_a);
        let hl4 = 0.0014 * m * (34.0 - t_a);
        let hl5 = 3.96 * f_cl * (x_n.powi(4) - (t_ra / 100.0).powi(4));
        let hl6 = f_cl * h_c * (t_cl - t_a);
        let pmv = (0.303 * (-0.036 * m).exp() + 0.028) * (m - hl1 - hl2 - hl3 - hl4 - hl5 - hl6);
        if pmv.is_finite() { pmv.clamp(-3.0, 3.0) } else { f64::NAN }
    }

    /// 📏️ The input ranges the predicted mean vote is defined for, [ISO 7730](https://www.iso.org/standard/39155.html) clause 4.1; outside them a vote is a number without a basis.
    pub const VOTE_TEMPERATURE_C: (f64, f64) = (10.0, 30.0);
    pub const VOTE_AIR_SPEED_M_S: (f64, f64) = (0.0, 1.0);
    pub const VOTE_METABOLIC_RATE_MET: (f64, f64) = (0.8, 4.0);
    pub const VOTE_CLOTHING_CLO: (f64, f64) = (0.0, 2.0);
    pub const VOTE_VAPOUR_PRESSURE_PA: f64 = 2700.0;

    /// 🚶️ The metabolic rates of the mainly sedentary activity the adaptive limits are made for, EN 16798-1 B.2.2.
    pub const ADAPTIVE_METABOLIC_RATE_MET: (f64, f64) = (1.0, 1.3);

    /// 🏃️ The air speed relative to the moving body [m/s], the air speed the predicted mean vote is defined with: the recorded one plus 0.3 m/s for each met above 1, [ASHRAE 55 addendum f](https://www.ashrae.org/file%20library/technical%20resources/standards%20and%20guidelines/standards%20addenda/55_2020_f_20210630.pdf).
    pub fn relative_air_speed_m_s(air_speed_m_s: f64, metabolic_rate_met: f64) -> f64 {
        air_speed_m_s + 0.3 * (metabolic_rate_met - 1.0).max(0.0)
    }

    /// 💧️ Partial water vapour pressure [Pa] of the room air, the saturation formula of ISO 7730 Annex D.
    pub fn vapour_pressure_pa(t_a_c: f64, rh_percent: f64) -> f64 {
        rh_percent * 10.0 * (16.6536 - 4030.183 / (t_a_c + 235.0)).exp()
    }

    pub fn ppd_from_pmv(pmv: f64) -> f64 {
        let pmv_c = pmv.clamp(-3.0, 3.0);
        100.0 - 95.0 * (-0.03353 * pmv_c.powi(4) - 0.2179 * pmv_c.powi(2)).exp()
    }

    /// 🔍 The operative temperature [°C] at which the ISO 7730 PMV equals `+limit` (`prefer_cool`) or `-limit`: the bracket [16, 30] °C is doubled outwards until the PMV crosses the target (within [-10, 60] °C), then bisected; `None` when no sign change exists or a vote on the way has no settled value.
    pub fn invert_t_op_for_pmv(rh: f64, v: f64, met: f64, clo: f64, limit: f64, prefer_cool: bool) -> Option<f64> {
        let target = if prefer_cool { limit } else { -limit };
        let g = |t: f64| pmv_iso7730_converged(t, rh, v, met, clo, 1e-12, 500) - target;
        let (mut lo, mut hi) = (16.0_f64, 30.0_f64);
        let mut width = hi - lo;
        while g(lo) * g(hi) > 0.0 && (lo > -10.0 || hi < 60.0) {
            lo = (lo - width).max(-10.0);
            hi = (hi + width).min(60.0);
            width *= 2.0;
        }
        let g_lo = g(lo);
        let crossing = g_lo * g(hi);
        if crossing.is_nan() || crossing > 0.0 {
            return None;
        }
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            let side = g(mid) * g_lo;
            if side.is_nan() {
                return None;
            }
            if side > 0.0 { lo = mid; } else { hi = mid; }
        }
        Some(0.5 * (lo + hi))
    }

    // --- ventilation rate method Table B.6/B.7 ---
    pub fn outdoor_air_per_person_l_s(cat: ComfortCategory) -> f64 {
        ndp_cell_common("ndp.en16798-1.outdoor-air.person", &[cat.key()])
    }
    pub fn outdoor_air_per_area_l_s_m2(cat: ComfortCategory, pollution: PollutionClass) -> f64 {
        let building = match pollution { PollutionClass::VeryLow => "very-low", PollutionClass::Low => "low", PollutionClass::NonLow => "non-low" };
        ndp_cell_common("ndp.en16798-1.outdoor-air.area", &[cat.key(), building])
    }
    /// 📐️ Required outdoor airflow [m³/h] = (n·q_p + A·q_a) · 3.6
    pub fn required_outdoor_air_m3_h(occupants: u32, area_m2: f64, cat: ComfortCategory, pollution: PollutionClass) -> f64 {
        let q_l_s = occupants as f64 * outdoor_air_per_person_l_s(cat) + area_m2 * outdoor_air_per_area_l_s_m2(cat, pollution);
        q_l_s * 3.6
    }

    /// 🫁 Hygienic minimum outdoor airflow in l/s per person, DIN EN 16798-1:2022-03 NA.5.1.1.
    pub fn hygienic_outdoor_air_per_person_l_s() -> f64 { ndp_common("ndp.en16798-1.outdoor-air.hygienic-min") }

    /// 🫁 Minimum design outdoor airflow in m³/h for non-residential occupancy with complete mixing, DIN EN 16798-1:2022-03 NA.5.1.1 and EN 16798-1:2019 B.3.1.1.
    pub fn hygienic_outdoor_air_minimum_m3_h(occupants: u32, usage: OccupancyType) -> f64 {
        match usage {
            OccupancyType::Residential => 0.0,
            _ => f64::from(occupants) * hygienic_outdoor_air_per_person_l_s() * 3.6,
        }
    }

    /// 👥️ Registry id of the typical design floor area per person [m²/person] of a usage category, EN 16798-1:2019 Annex B; `None` where the standard defines no typical occupancy for the use. The value is an unverified registry row until it is double-keyed from the print.
    pub fn typical_occupancy_ndp(usage: OccupancyType) -> Option<&'static str> {
        match usage {
            OccupancyType::Office => Some("ndp.en16798-1.occupancy.office"),
            OccupancyType::Meeting => Some("ndp.en16798-1.occupancy.meeting"),
            OccupancyType::Classroom => Some("ndp.en16798-1.occupancy.classroom"),
            OccupancyType::Retail => Some("ndp.en16798-1.occupancy.retail"),
            OccupancyType::Residential | OccupancyType::Kitchen | OccupancyType::Corridor => None,
        }
    }

    /// 🏠 EN 16798-1:2019 Table B.10 default total rates for an office with non-adapted people.
    pub fn predefined_office_rates(cat: ComfortCategory) -> (f64, f64) {
        let rate = |basis| ndp_cell("ndp.en16798-1.outdoor-air.office", &[cat.key(), basis], AnnexChoice::En);
        (rate("person"), rate("area"))
    }

    /// 🏘️ EN 16798-1:2019 Table B.11 adapted-person and building rates for residential supply.
    pub fn residential_perceived_rates(cat: ComfortCategory) -> Option<(f64, f64)> {
        Some((dwelling_rate(cat, "person-with-area")?, dwelling_rate(cat, "area")?))
    }

    fn dwelling_rate(cat: ComfortCategory, basis: &str) -> Option<f64> {
        (cat != ComfortCategory::IV).then(|| ndp_cell("ndp.en16798-1.outdoor-air.dwelling", &[cat.key(), basis], AnnexChoice::En))
    }

    /// 🫁 Registry id of the CO₂ emission rate per person [l/h] that Method 2 dilutes, EN 16798-1:2019 Annex B; `None` where no occupant emission enters the airflow. The value is an unverified registry row until it is double-keyed from the print.
    pub fn co2_emission_ndp(method: VentMethod, occupants: u32) -> Option<&'static str> {
        (method == VentMethod::Method2LimitConcentration && occupants > 0).then_some("ndp.en16798-1.co2-emission.person")
    }

    /// 📋️ An airflow design basis that cannot supply a numerical target for the given inputs.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum OutdoorAirBasisGap {
        OutsideDefaultTable,
        GermanMethod3,
        GermanResidentialBasis,
        ResidentialRoomType,
        ResidentialEmissionRate,
        GermanVeryLowPollutionEvidence,
        NoPositiveCo2Gradient,
    }

    /// 🏠️ Returns the Table B.12 concentration increment above outdoors in ppm for an explicit residential room.
    pub fn residential_co2_above_outdoor_ppm(usage_type: &str, cat: ComfortCategory) -> Option<f64> {
        Some(ndp_cell("ndp.en16798-1.co2.dwelling", &[residential_room(usage_type)?, cat.key()], AnnexChoice::En))
    }

    /// 🛏️ Table B.12 room of an explicit residential use; `None` where the document names only a dwelling.
    pub fn residential_room(usage_type: &str) -> Option<&'static str> {
        match usage_type { "residential_living" => Some("living"), "residential_bedroom" => Some("bedroom"), _ => None }
    }

    /// 🌬️ Resolves the residential supply room before applying a design method, without guessing the room type.
    #[allow(clippy::too_many_arguments, reason = "the design basis uses the annex, room and physical zone inputs")]
    pub fn required_outdoor_air_for_room(annex: AnnexChoice, method: VentMethod, occupants: u32, area_m2: f64, cat: ComfortCategory, usage: OccupancyType, pollution: PollutionClass, usage_type: &str) -> Result<f64, OutdoorAirBasisGap> {
        if annex == AnnexChoice::En && usage == OccupancyType::Residential {
            residential_room(usage_type).ok_or(OutdoorAirBasisGap::ResidentialRoomType)?;
        }
        let co2_limit_above_ppm = if method == VentMethod::Method2LimitConcentration && occupants > 0 { co2_above_outdoor_ppm(annex, cat) } else { 0.0 };
        required_outdoor_air_for_method(annex, method, occupants, area_m2, cat, usage, pollution, co2_limit_above_ppm)
    }

    /// 🏘️ Resolves the NA.5 dwelling-unit scope before applying the category II non-residential Method 1 rates.
    pub fn required_outdoor_air_for_zone(annex: AnnexChoice, zone: &semio_s_artifact_norm_din16798_model::ZoneDocument) -> Result<f64, OutdoorAirBasisGap> {
        let usage = parse_usage(&zone.usage_type);
        if annex == AnnexChoice::De && usage == OccupancyType::Residential {
            use semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation as Operation;
            if zone.vent_method.trim() == "method_3_predefined_rates" { return Err(OutdoorAirBasisGap::GermanMethod3); }
            let unit = zone.unoccupied_ventilation.as_ref().ok_or(OutdoorAirBasisGap::GermanResidentialBasis)?;
            if !matches!(unit.operation, Operation::ResidentialReduced | Operation::ResidentialShutdown)
                || !unit.assessed_area_m2.is_finite() || unit.assessed_area_m2 <= 250.0
                || !matches!(zone.usage_type.as_str(), "residential_living" | "residential_bedroom")
                || !matches!(zone.comfort_category.trim(), "II" | "ii" | "2")
                || zone.vent_method.trim() != "method_1_perceived_air_quality"
                || !zone.floor_area_m2.is_finite() || zone.floor_area_m2 <= 0.0 { return Err(OutdoorAirBasisGap::GermanResidentialBasis); }
            let pollution = match zone.pollution_class.trim() {
                "low" => PollutionClass::Low,
                "non_low" => PollutionClass::NonLow,
                "very_low" => return Err(OutdoorAirBasisGap::GermanVeryLowPollutionEvidence),
                _ => return Err(OutdoorAirBasisGap::GermanResidentialBasis),
            };
            return Ok(required_outdoor_air_m3_h(zone.occupants, zone.floor_area_m2, ComfortCategory::II, pollution));
        }
        required_outdoor_air_for_room(annex, VentMethod::parse(&zone.vent_method), zone.occupants, zone.floor_area_m2, parse_category(&zone.comfort_category), usage, parse_pollution(&zone.pollution_class), &zone.usage_type)
    }

    /// 🌬️ Required outdoor air [m³/h] for EN 16798-1:2019 design methods with complete mixing.
    #[allow(clippy::too_many_arguments, reason = "the design basis uses the annex, use, category and physical zone inputs")]
    pub fn required_outdoor_air_for_method(
        annex: AnnexChoice,
        method: VentMethod,
        occupants: u32,
        area_m2: f64,
        cat: ComfortCategory,
        usage: OccupancyType,
        pollution: PollutionClass,
        co2_limit_above_ppm: f64,
    ) -> Result<f64, OutdoorAirBasisGap> {
        if annex == AnnexChoice::De {
            if method == VentMethod::Method3PredefinedRates {
                return Err(OutdoorAirBasisGap::GermanMethod3);
            }
            if usage == OccupancyType::Residential {
                return Err(OutdoorAirBasisGap::GermanResidentialBasis);
            }
            if method == VentMethod::Method1PerceivedAirQuality && pollution == PollutionClass::VeryLow {
                return Err(OutdoorAirBasisGap::GermanVeryLowPollutionEvidence);
            }
        }
        if annex == AnnexChoice::En && usage == OccupancyType::Residential && method == VentMethod::Method2LimitConcentration { return Err(OutdoorAirBasisGap::ResidentialEmissionRate); }
        let people = f64::from(occupants);
        let outside = OutdoorAirBasisGap::OutsideDefaultTable;
        match (method, usage) {
            (VentMethod::Method1PerceivedAirQuality, OccupancyType::Residential) => {
                let (person, area) = residential_perceived_rates(cat).ok_or(outside)?;
                Ok((people * person + area_m2 * area) * 3.6)
            }
            (VentMethod::Method1PerceivedAirQuality, _) => Ok(required_outdoor_air_m3_h(occupants, area_m2, cat, pollution)),
            (VentMethod::Method3PredefinedRates, OccupancyType::Residential) => {
                Ok(people * dwelling_rate(cat, "person-only").ok_or(outside)? * 3.6)
            }
            (VentMethod::Method3PredefinedRates, OccupancyType::Office) if pollution == PollutionClass::Low => {
                let (person, area) = predefined_office_rates(cat);
                Ok((people * person).max(area_m2 * area) * 3.6)
            }
            (VentMethod::Method3PredefinedRates, _) => Err(outside),
            (VentMethod::Method2LimitConcentration, _) if occupants == 0 => Ok(0.0),
            (VentMethod::Method2LimitConcentration, _) if co2_limit_above_ppm.is_finite() && co2_limit_above_ppm > 0.0 => {
                let co2_emission_l_h = co2_emission_ndp(method, occupants).and_then(|id| semio_s_plugin_norm_compliance::ndp_number_opt(id, annex)).ok_or(outside)?;
                Ok(people * co2_emission_l_h * 1000.0 / co2_limit_above_ppm)
            }
            (VentMethod::Method2LimitConcentration, _) => Err(OutdoorAirBasisGap::NoPositiveCo2Gradient),
        }
    }

    /// 💨 ISO 7730 draught rate DR [%] in the validated local-air input range.
    pub fn draught_rate_percent(t_a_c: f64, air_speed_m_s: f64, turbulence_intensity_percent: f64) -> Option<f64> {
        if !(20.0..=26.0).contains(&t_a_c) || !(0.0..0.5).contains(&air_speed_m_s)
            || !(10.0..=60.0).contains(&turbulence_intensity_percent)
        {
            return None;
        }
        Some(draught_prediction(t_a_c, air_speed_m_s, turbulence_intensity_percent))
    }

    fn draught_prediction(t_a_c: f64, air_speed_m_s: f64, turbulence_intensity_percent: f64) -> f64 {
        let speed = air_speed_m_s.max(0.05);
        let dr = (34.0 - t_a_c) * (speed - 0.05).powf(0.62) * (0.37 * speed * turbulence_intensity_percent + 3.14);
        dr.min(100.0)
    }

    /// ❄️ The draught rate the recorded air speed gives in winter with the air temperature it belongs to: the winter design temperature, or the nearest one the equation covers.
    pub fn winter_draught_rate(zone: &semio_s_artifact_norm_din16798_model::ZoneDocument) -> Option<(f64, f64)> {
        let t_a_c = zone.t_op_winter_c.clamp(20.0, 26.0);
        draught_rate_percent(t_a_c, zone.air_speed_m_s, zone.turbulence_intensity_percent).map(|rate| (t_a_c, rate))
    }

    /// 🔧 Maximum speed at the selected draught rate, bracketed by an already failing speed.
    pub fn maximum_air_speed_for_draught(t_a_c: f64, speed_m_s: f64, turbulence: f64, limit: f64) -> f64 {
        let (mut passing, mut failing) = (0.05, speed_m_s);
        for _ in 0..32 {
            let trial = (passing + failing) * 0.5;
            if draught_prediction(t_a_c, trial, turbulence) <= limit {
                passing = trial;
            } else {
                failing = trial;
            }
        }
        (passing * 1000.0).floor() / 1000.0
    }

    /// 🧊️ Draught rate design limits from Table B.3 or NA.4 for categories I to III.
    pub fn draught_limit_percent(annex: AnnexChoice, cat: ComfortCategory) -> Option<f64> {
        (cat != ComfortCategory::IV).then(|| ndp_cell("ndp.en16798-1.draught", &[cat.key()], annex))
    }

}

pub mod part_3 {
    use crate::*;
    use semio_s_plugin_norm_compliance::{NdpValue, ndp, ndp_cell_common, ndp_common};

    /// 🌬️ DIN EN 16798-3:2017 §10.1.2 outdoor airflow at room diffusers from the breathing-zone design and evidenced effectiveness.
    pub fn project_outdoor_air_at_diffusers_m3_h(breathing_zone_m3_h: f64, effectiveness: f64) -> Option<f64> {
        if !breathing_zone_m3_h.is_finite() || breathing_zone_m3_h < 0.0 || !effectiveness.is_finite() || effectiveness <= 0.0 {
            return None;
        }
        let outdoor_air_m3_h = breathing_zone_m3_h / effectiveness;
        outdoor_air_m3_h.is_finite().then_some(outdoor_air_m3_h)
    }

    /// 🫁 Outdoor airflow at the diffusers that brings the hygienic minimum, stated for complete mixing, to the breathing zone; an effectiveness above 1 never lowers the minimum.
    pub fn hygienic_outdoor_air_at_diffusers_m3_h(minimum_m3_h: f64, effectiveness: f64) -> f64 {
        minimum_m3_h / effectiveness.min(1.0)
    }

    /// 🧾️ Returns documented effectiveness and diffuser airflow when the project supplies an applicable basis.
    pub fn recorded_project_outdoor_air(
        document: &semio_s_artifact_norm_din16798_model::Din16798Snapshot,
        zone: &ZoneDocument,
        breathing_zone_m3_h: impl FnOnce() -> Option<f64>,
    ) -> Result<Option<(f64, f64)>, ()> {
        let factor = match (zone.ventilation_effectiveness, zone.ventilation_effectiveness_reference.as_deref()) {
            (None, None) => return Ok(None),
            (Some(factor), Some(reference)) if !reference.trim().is_empty() => factor,
            _ => return Err(()),
        };
        let mut linked = document.vent_systems.iter().filter(|system| system.id == zone.vent_system_id);
        let valid_system = linked.next().is_some_and(|system| matches!(system.system_type.trim(), "central_mech" | "decentral_mech"))
            && linked.next().is_none();
        let non_residential = matches!(zone.usage_type.trim().to_ascii_lowercase().as_str(), "office" | "classroom" | "retail" | "meeting" | "kitchen" | "corridor");
        if !valid_system || !non_residential {
            return Err(());
        }
        let required = breathing_zone_m3_h().and_then(|flow| project_outdoor_air_at_diffusers_m3_h(flow, factor));
        required.map(|flow| Some((factor, flow))).ok_or(())
    }

    /// 🏢️ What method 1 asks for in a non-residential room designed by method 2, at the diffusers: method 2 counts the CO₂ of the persons alone, method 1 the emissions of the building too.
    pub fn perceived_air_beside_dilution_m3_h(document: &semio_s_artifact_norm_din16798_model::Din16798Snapshot, zone: &ZoneDocument) -> Option<f64> {
        if VentMethod::parse(&zone.vent_method) != VentMethod::Method2LimitConcentration || parse_usage(&zone.usage_type) == OccupancyType::Residential {
            return None;
        }
        let flow = crate::part_1::required_outdoor_air_m3_h(zone.occupants, zone.floor_area_m2, parse_category(&zone.comfort_category), parse_pollution(&zone.pollution_class));
        Some(match recorded_project_outdoor_air(document, zone, || Some(flow)) {
            Ok(Some((_, at_diffusers))) => at_diffusers,
            _ => flow,
        })
    }

    #[test]
    fn calculation_of_outdoor_air_at_diffusers_matches_neutral_vectors() {
        let vectors = include_str!("../../../../🧪️tests/🧫️fixtures/outdoor-air-effectiveness.tsv");
        for line in vectors.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let actual = project_outdoor_air_at_diffusers_m3_h(fields[1].parse().unwrap(), fields[2].parse().unwrap());
            assert_eq!(actual, fields[3].parse().ok(), "{}", fields[0]);
        }
    }

    /// 🔖️ Registry ids of the upper limits [W/(m³/s)] of the specific fan power classes SFP 0 to SFP 7.
    pub const SFP_NDPS: [&str; 8] = [
        "ndp.en16798-3.sfp.class-0-max", "ndp.en16798-3.sfp.class-1-max", "ndp.en16798-3.sfp.class-2-max", "ndp.en16798-3.sfp.class-3-max",
        "ndp.en16798-3.sfp.class-4-max", "ndp.en16798-3.sfp.class-5-max", "ndp.en16798-3.sfp.class-6-max", "ndp.en16798-3.sfp.class-7-max",
    ];

    /// 🔖️ Registry id of the class limit; `None` for a class that does not exist.
    pub fn sfp_ndp(class: u8) -> Option<&'static str> {
        SFP_NDPS.get(usize::from(class)).copied()
    }

    /// 🌀️ Upper limit of the class; a class that does not exist is shown against SFP 7.
    pub fn sfp_bound(class: u8) -> f64 {
        ndp_common(sfp_ndp(class).unwrap_or(SFP_NDPS[7]))
    }

    /// 🔖️ Registry id of the assumed minimum heat-recovery efficiency, 73 % of [Regulation (EU) No 1253/2014](https://eur-lex.europa.eu/eli/reg/2014/1253/oj), Annex III.
    pub const HEAT_RECOVERY_NDP: &str = "ndp.en16798-3.heat-recovery.eta-min";

    /// 🎯 Minimum heat-recovery temperature efficiency for balanced mechanical systems ; see [`HEAT_RECOVERY_NDP`].
    pub fn heat_recovery_eta_min(system_type: &str) -> Option<f64> {
        match VentSystemType::parse(system_type) {
            VentSystemType::CentralMech | VentSystemType::DecentralMech => Some(ndp_common(HEAT_RECOVERY_NDP)),
            VentSystemType::Natural => None,
        }
    }

    /// 🧽 Rank of a supply filter class; higher is finer, 0 is unknown.
    pub fn filter_rank(class: &str) -> u8 {
        match class {
            "ePM1_80_G" | "ePM1≥80+G" => 5,
            "ePM1_80" | "ePM1≥80" => 4,
            "ePM1_55" | "ePM1≥55" | "ePM1_50" => 3,
            "ePM2_5_65" | "ePM2.5_65" => 2,
            "ePM10_50" | "ePM10≥50" | "G4" => 1,
            _ => 0,
        }
    }

    /// 🔖️ Registry id of the assumed supply filter for an outdoor air class; see [Eurovent 4/23](https://www.eurovent.eu/) for the pairing with supply air classes that the assumption leaves out.
    pub fn required_filter_ndp(oda: &str) -> &'static str {
        match oda.trim().to_ascii_uppercase().as_str() {
            "ODA1" => "ndp.en16798-3.filter.oda1",
            "ODA3" => "ndp.en16798-3.filter.oda3",
            "ODA4" => "ndp.en16798-3.filter.oda4",
            _ => "ndp.en16798-3.filter.oda2",
        }
    }

    /// 🧽 Assumed supply filter class and its rank for an outdoor air class; a row without a class asks for more than any filter gives.
    pub fn required_filter_for_oda(oda: &str) -> (&'static str, u8) {
        match ndp(required_filter_ndp(oda)).map(|row| row.recommended) {
            Some(NdpValue::Text(class)) => (class, filter_rank(class)),
            _ => ("", u8::MAX),
        }
    }

    /// 🌬️ EN 16798-3:2017 Table 19 leakage limit in m³/(s·m²).
    pub fn duct_leakage_limit(class: &str, pressure_pa: f64) -> Option<f64> {
        if !pressure_pa.is_finite() || pressure_pa <= 0.0 { return None; }
        let key = match class.trim().to_ascii_uppercase().as_str() {
            "ATC6" | "ATC 6" => "atc-6", "A" | "ATC5" | "ATC 5" => "atc-5",
            "B" | "ATC4" | "ATC 4" => "atc-4", "C" | "ATC3" | "ATC 3" => "atc-3",
            "D" | "ATC2" | "ATC 2" => "atc-2", "ATC1" | "ATC 1" => "atc-1", _ => return None,
        };
        let cell = |key| ndp_cell_common("ndp.en16798-3.duct.leakage", &[key]);
        let limit = cell(key) * pressure_pa.powf(cell("exponent")) * 0.001;
        limit.is_finite().then_some(limit)
    }
}

pub mod part_5_1 {
    use crate::*;
    use semio_s_plugin_norm_compliance::ndp_common;

    pub fn fan_energy_kwh(sfp: f64, q_v: f64, t_run: f64) -> Option<f64> {
        if !sfp.is_finite() || sfp < 0.0 || !q_v.is_finite() || q_v < 0.0 || !(0.0..=8784.0).contains(&t_run) {
            return None;
        }
        let energy = (sfp / 1000.0) * q_v * t_run;
        energy.is_finite().then_some(energy)
    }

    /// 🌙️ The strictest assumed night setback [K] any zone of the building asks for with its registry id; `None` without a zone.
    pub fn building_night_setback_min_k(zones: &[ZoneDocument]) -> Option<(&'static str, f64)> {
        zones.iter().map(|zone| night_setback_ndp(parse_usage(&zone.usage_type))).map(|id| (id, ndp_common(id))).max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// 🔖️ Registry id of the assumed minimum night setback of a use.
    pub fn night_setback_ndp(usage: OccupancyType) -> &'static str {
        match usage {
            OccupancyType::Residential => "ndp.en16798-5-1.night-setback.residential",
            OccupancyType::Office | OccupancyType::Meeting | OccupancyType::Classroom => "ndp.en16798-5-1.night-setback.daytime",
            _ => "ndp.en16798-5-1.night-setback.other",
        }
    }
}
