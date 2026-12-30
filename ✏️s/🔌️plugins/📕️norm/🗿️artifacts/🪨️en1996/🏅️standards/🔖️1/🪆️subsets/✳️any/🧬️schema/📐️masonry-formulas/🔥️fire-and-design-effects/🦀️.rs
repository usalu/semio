//! ⚖️ Design effects of the EN 1996 masonry checks: the EN 1990 combinations of the wall load cases and their governing effects. See [`super`].

use super::*;

#[derive(Clone, Debug)]
/// 🧾 ULS design effects of one combination: normal force at top, mid-height and bottom [N], the force of the whole wall at mid-height if every metre were loaded like the most loaded one below the concentrated loads [N], the share the floor brings into the top [N], the part of every force that presses centrically, as tendons do [N], base shear [N], its share at the wall head [N], the earth resultant [N], lateral pressure [Pa], whether the permanent load counts as relieving, and the combination labels.
pub struct DesignEffects {
    pub n_top: f64,
    pub n_mid: f64,
    pub n_bot: f64,
    pub n_peak: f64,
    pub n_floor: f64,
    pub n_centric: f64,
    pub v: f64,
    pub v_head: f64,
    pub earth_n: f64,
    pub w_pa: f64,
    pub relieving: bool,
    pub combo_en: String,
    pub combo_de: String,
}

/// ⚖️ The EN 1990 partial and combination factors of the annex from the registry (`ActionFactors`): persistent, or accidental when `exceptional`; the reliability class of the document scales γ by K_FI.
pub fn action_factors(annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, exceptional: bool) -> semio_s_plugin_norm_compliance::ActionFactors {
    semio_s_plugin_norm_compliance::ActionFactors::new(annex, reliability_class, if exceptional { DesignSituation::Accidental } else { DesignSituation::Persistent })
}

/// 🚨️ Whether a load case is combined as an accidental or seismic situation (EN 1990 6.4.3.3 and 6.4.3.4): by its own situation or by the accidental situation of the document.
pub fn exceptional_situation(lc: &WallLoadCase, default_situation: DesignSituation) -> bool {
    matches!(DesignSituation::from(lc.design_situation), DesignSituation::Accidental | DesignSituation::Seismic) || matches!(default_situation, DesignSituation::Accidental)
}

/// ⚖️ Partial factor γ_Q of the variable action, 1.0 in the accidental and seismic situations.
pub fn gamma_q(annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, exceptional: bool) -> f64 {
    action_factors(annex, reliability_class, exceptional).gamma_q_building()
}

/// 🏋️ One characteristic vertical action at the wall head [N]: the share pressing on the wall, the part of it that comes through the floor, and the share lifting the wall.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VerticalAction {
    pub down: f64,
    pub floor: f64,
    pub up: f64,
}

/// ⚖️ Characteristic vertical action of one origin in a load case: the slab load and the concentrated loads that belong to it.
pub fn vertical_action(lc: &WallLoadCase, origin: ConcentratedAction) -> VerticalAction {
    let slab = match origin {
        ConcentratedAction::Permanent => lc.g_k_slab_n,
        ConcentratedAction::Imposed => lc.q_k_imposed_pa * lc.tributary_area_m2,
        ConcentratedAction::Snow => lc.q_k_snow_pa * lc.tributary_area_m2,
    };
    let beams = || lc.concentrated.iter().filter(move |c| c.action == origin).map(|c| c.force_n);
    VerticalAction { down: slab.max(0.0) + beams().map(|f| f.max(0.0)).sum::<f64>(), floor: slab.max(0.0), up: (-slab).max(0.0) + beams().map(|f| (-f).max(0.0)).sum::<f64>() }
}

/// 🌬️ Characteristic wind pressure on the wall face [Pa]; pressure and suction load the wall alike.
pub fn wind_pressure_pa(lc: &WallLoadCase) -> f64 {
    (lc.q_p_wind_pa * lc.c_pe).abs()
}

/// 🏞️ Largest moment [N·m] of a storey-high strip pinned at both ends under the triangular earth pressure of the resultant `h_n` [N]: 2·H·h/(9·√3).
pub fn earth_moment_nm(h_n: f64, height_m: f64) -> f64 {
    h_n.abs() * height_m * 2.0 / (9.0 * 3f64.sqrt())
}

/// 🌍️ The design situation in which a load case is combined: its own accidental or seismic one, else the accidental one of the document, else the persistent one.
pub fn combined_situation(lc: &WallLoadCase, default_situation: DesignSituation) -> DesignSituation {
    match DesignSituation::from(lc.design_situation) {
        DesignSituation::Seismic => DesignSituation::Seismic,
        _ if exceptional_situation(lc, default_situation) => DesignSituation::Accidental,
        _ => DesignSituation::Persistent,
    }
}

/// 🎛️ Combination factors of a variable action with the row `(ψ₀, ψ₁, ψ₂)`, as leading and as accompanying action: 1 and ψ₀ in the persistent and transient situations (EN 1990 6.10), ψ₁ and ψ₂ in the accidental (6.11), ψ₂ and ψ₂ in the seismic one (6.12).
pub fn combination_factors((psi_0, psi_1, psi_2): (f64, f64, f64), situation: DesignSituation) -> (f64, f64) {
    match situation {
        DesignSituation::Seismic => (psi_2, psi_2),
        DesignSituation::Accidental => (psi_1, psi_2),
        _ => (1.0, psi_0),
    }
}

/// 🧾 Characteristic actions of one load case on the whole wall: vertical actions at the head [N], self-weight [N], base shear of wind and of earth pressure [N], the wind pressure [Pa] and, for every place below a concentrated load, the permanent, imposed and snow force the whole wall would carry at mid-height if it were loaded everywhere like there [N].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WallActions {
    pub permanent: VerticalAction,
    pub imposed: VerticalAction,
    pub snow: VerticalAction,
    pub self_weight_n: f64,
    pub wind_shear_n: f64,
    pub earth_shear_n: f64,
    pub wind_pa: f64,
    pub peaks: Vec<[f64; 3]>,
}

/// 🎛️ Partial factors of one factor set and the leading and accompanying combination factors of every variable action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombinationFactors {
    pub permanent_sup: f64,
    pub permanent_inf: f64,
    pub variable: f64,
    pub imposed: (f64, f64),
    pub snow: (f64, f64),
    pub wind: (f64, f64),
}

/// 🧮️ Every EN 1990 combination that can govern a wall: each acting variable action leading with the wall pressed, each lifting one leading, and last the wind leading with the least vertical force. Relieving actions take γ_G,inf when permanent and are left out when variable; earth pressure is present in every combination.
pub fn combine(actions: &WallActions, factors: &CombinationFactors) -> Vec<DesignEffects> {
    let WallActions { permanent, imposed, snow, self_weight_n, wind_shear_n, earth_shear_n, wind_pa, .. } = *actions;
    let CombinationFactors { permanent_sup, permanent_inf, variable, .. } = *factors;
    let effects = |gamma_g: f64, down: bool, (on_imposed, on_snow, on_wind): (f64, f64, f64), (combo_en, combo_de): (&str, &str)| {
        let shift = if down { variable * (on_imposed * imposed.down + on_snow * snow.down) - permanent_inf * permanent.up } else { -permanent_sup * permanent.up - variable * (on_imposed * imposed.up + on_snow * snow.up) };
        let floor = if down { variable * (on_imposed * imposed.floor + on_snow * snow.floor) } else { 0.0 };
        let n_mid = gamma_g * (permanent.down + 0.5 * self_weight_n) + shift;
        let above = |[g, q, s]: &[f64; 3]| gamma_g * (g - permanent.down) + if down { variable * (on_imposed * (q - imposed.down) + on_snow * (s - snow.down)) } else { 0.0 };
        DesignEffects {
            n_top: gamma_g * permanent.down + shift,
            n_mid,
            n_peak: n_mid + actions.peaks.iter().map(above).fold(0.0, f64::max),
            n_bot: gamma_g * (permanent.down + self_weight_n) + shift,
            n_floor: gamma_g * permanent.floor + floor,
            n_centric: 0.0,
            v: variable * (on_wind * wind_shear_n + earth_shear_n),
            v_head: variable * (on_wind * wind_shear_n + earth_shear_n / 3.0),
            earth_n: variable * earth_shear_n,
            w_pa: variable * on_wind * wind_pa,
            relieving: !down,
            combo_en: combo_en.into(),
            combo_de: combo_de.into(),
        }
    };
    let by_imposed = (factors.imposed.0, factors.snow.1, factors.wind.1);
    let by_snow = (factors.imposed.1, factors.snow.0, factors.wind.1);
    let by_wind = (factors.imposed.1, factors.snow.1, factors.wind.0);
    let mut out = vec![effects(permanent_sup, true, by_imposed, ("ULS max-N: γ_G·G+γ_Q·(Q_imposed+ψ·Q_snow+ψ·W)", "GZT max-N: γ_G·G+γ_Q·(Q_Nutz+ψ·Q_Schnee+ψ·W)"))];
    if snow.down > 0.0 {
        out.push(effects(permanent_sup, true, by_snow, ("ULS max-N: γ_G·G+γ_Q·(Q_snow+ψ·Q_imposed+ψ·W)", "GZT max-N: γ_G·G+γ_Q·(Q_Schnee+ψ·Q_Nutz+ψ·W)")));
    }
    if wind_pa > 0.0 {
        out.push(effects(permanent_sup, true, by_wind, ("ULS max-N: γ_G·G+γ_Q·(W+ψ·Q_imposed+ψ·Q_snow)", "GZT max-N: γ_G·G+γ_Q·(W+ψ·Q_Nutz+ψ·Q_Schnee)")));
    }
    if imposed.up > 0.0 {
        out.push(effects(permanent_inf, false, by_imposed, ("ULS min-N: γ_G,inf·G−γ_Q·(Q_imposed+ψ·Q_snow)", "GZT min-N: γ_G,inf·G−γ_Q·(Q_Nutz+ψ·Q_Schnee)")));
    }
    if snow.up > 0.0 {
        out.push(effects(permanent_inf, false, by_snow, ("ULS min-N: γ_G,inf·G−γ_Q·(Q_snow+ψ·Q_imposed)", "GZT min-N: γ_G,inf·G−γ_Q·(Q_Schnee+ψ·Q_Nutz)")));
    }
    out.push(effects(permanent_inf, false, by_wind, ("ULS min-N/max-H: γ_G,inf·G+γ_Q·(W+H_earth)", "GZT min-N/max-H: γ_G,inf·G+γ_Q·(W+H_Erde)")));
    out
}

/// 🏋️ The permanent, imposed and snow force [N] the whole wall would carry at mid-height if every metre were loaded like the place where the spread of each concentrated load begins: the floor load spread over the bearing length and every pressing concentrated load over its own effective length ([`mid_spread_m`]). The density of overlapping spreads is largest where one of them begins (EN 1996-1-1 6.1.3).
pub fn mid_peaks_n(wall: &MasonryWall, lc: &WallLoadCase) -> Vec<[f64; 3]> {
    let bearing = bearing_length_m(wall);
    let pressing: Vec<_> = lc.concentrated.iter().filter(|c| c.force_n > 0.0).map(|c| (c, mid_spread_m(wall, c), effective_bearing_length_m(wall, c).max(1e-3))).collect();
    pressing
        .iter()
        .map(|(_, (at, _), _)| {
            [ConcentratedAction::Permanent, ConcentratedAction::Imposed, ConcentratedAction::Snow].map(|origin| {
                let here = pressing.iter().filter(|(c, (start, end), _)| c.action == origin && *start <= *at && *at <= *end);
                vertical_action(lc, origin).floor + here.map(|(c, _, length)| c.force_n * (bearing / length).max(1.0)).sum::<f64>()
            })
        })
        .collect()
}

/// 🎛️ Design factor of one concentrated load as the leading action of its load case: γ_G of a permanent load, γ_Q with the combination factor of its category otherwise.
pub fn concentrated_factor(annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, default_situation: DesignSituation, lc: &WallLoadCase, action: ConcentratedAction) -> f64 {
    let factors = action_factors(annex, reliability_class, exceptional_situation(lc, default_situation));
    match action {
        ConcentratedAction::Permanent => factors.gamma_g_sup(),
        ConcentratedAction::Imposed => factors.gamma_q_building() * combination_factors(psi_imposed(annex, lc.imposed_category.as_str()).unwrap_or((1.0, 1.0, 1.0)), combined_situation(lc, default_situation)).0,
        ConcentratedAction::Snow => factors.gamma_q_building() * combination_factors(factors.psi("snow").as_tuple(), combined_situation(lc, default_situation)).0,
    }
}

/// 🔥️ Largest vertical force of the fire situation at the foot of the wall [N] over its load cases: the permanent actions with ψ₁ of the leading and ψ₂ of the accompanying variable action (EN 1990 6.11, EN 1996-1-2 2.4).
pub fn fire_force_n(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    wall.load_cases
        .iter()
        .map(|lc| {
            let [g, q, s] = [ConcentratedAction::Permanent, ConcentratedAction::Imposed, ConcentratedAction::Snow].map(|origin| vertical_action(lc, origin).down);
            let (_, imposed_1, imposed_2) = psi_imposed(annex, lc.imposed_category.as_str()).unwrap_or((1.0, 1.0, 1.0));
            let snow = action_factors(annex, semio_s_plugin_norm_compliance::ReliabilityClass::RC2, true).psi("snow");
            g + self_weight_n(wall) + (imposed_1 * q + snow.psi_2 * s).max(snow.psi_1 * s + imposed_2 * q)
        })
        .fold(0.0, f64::max)
}

/// 🔥️ The largest vertical force of the fire situation over the reduction factor Φ of its section [N], over the load cases of the wall, their combinations and the top, middle and bottom: the actions of [`fire_force_n`] with the earth pressure and without wind, their eccentricities as in the cold design ([`compression_stations`]).
pub fn fire_demand_n(annex: AnnexChoice, wall: &MasonryWall) -> f64 {
    let snow = action_factors(annex, semio_s_plugin_norm_compliance::ReliabilityClass::RC2, true).psi("snow");
    wall.load_cases
        .iter()
        .flat_map(|lc| {
            let (_, imposed_1, imposed_2) = psi_imposed(annex, lc.imposed_category.as_str()).unwrap_or((1.0, 1.0, 1.0));
            let [permanent, imposed, on_snow] = [ConcentratedAction::Permanent, ConcentratedAction::Imposed, ConcentratedAction::Snow].map(|origin| VerticalAction { up: 0.0, ..vertical_action(lc, origin) });
            let actions = WallActions { permanent, imposed, snow: on_snow, self_weight_n: self_weight_n(wall), earth_shear_n: lc.h_k_earth_n.abs(), peaks: mid_peaks_n(wall, lc), ..WallActions::default() };
            let factors = CombinationFactors { permanent_sup: 1.0, permanent_inf: 1.0, variable: 1.0, imposed: (imposed_1, imposed_2), snow: (snow.psi_1, snow.psi_2), wind: (0.0, 0.0) };
            combine(&actions, &factors).into_iter().filter(|e| !e.relieving).map(move |e| station_demands(annex, wall, lc, &e).into_iter().fold(0.0, f64::max))
        })
        .fold(0.0, f64::max)
}

/// 🔥 Load ratio μ_fi = N_Ed,fi/N_Rd of the wall, N_Rd with the smallest Φ of its sections ([`fire_demand_n`]).
pub fn fire_load_ratio(annex: AnnexChoice, masonry_class: MasonryClass, default_situation: DesignSituation, wall: &MasonryWall) -> f64 {
    let gamma_m = AnnexParams::for_document(annex, masonry_class, default_situation).gamma_m();
    fire_demand_n(annex, wall) / (f_d_pa(annex, wall, gamma_m, false) * bearing_area_m2(annex, wall)).max(1e-9)
}

/// 🔥️ Reduction factor Φ of the section left by a fire that takes `depth_m` from both faces, for the force [`fire_force_n`]; 0 when nothing is left.
pub fn fire_section_phi(annex: AnnexChoice, wall: &MasonryWall, depth_m: f64) -> f64 {
    let thickness_m = wall.thickness_m - 2.0 * depth_m;
    if thickness_m <= 0.0 || wall.load_cases.is_empty() {
        return 0.0;
    }
    let left = MasonryWall { thickness_m, ..wall.clone() };
    (fire_force_n(annex, &left) / fire_demand_n(annex, &left).max(1e-9)).clamp(0.0, 1.0)
}

/// ⚖️ The EN 1990 ULS design effects of one load case ([`combine`]). When a load lifts the wall, the combinations of the equilibrium factor set (EN 1990 6.4.3, set A) in which the wall head lifts off are added. The model has no accidental or seismic lateral action, so the wind stays whole in those situations.
pub fn design_effects(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, default_sit: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> Vec<DesignEffects> {
    let [permanent, imposed, snow] = [ConcentratedAction::Permanent, ConcentratedAction::Imposed, ConcentratedAction::Snow].map(|origin| vertical_action(lc, origin));
    let wind_pa = wind_pressure_pa(lc);
    let actions = WallActions { permanent, imposed, snow, self_weight_n: self_weight_n(wall), wind_shear_n: 0.5 * wind_pa * wall.height_m * wall.length_m, earth_shear_n: lc.h_k_earth_n.abs(), wind_pa, peaks: mid_peaks_n(wall, lc) };
    let exceptional = exceptional_situation(lc, default_sit);
    let situation = combined_situation(lc, default_sit);
    let strength = action_factors(annex, reliability_class, exceptional);
    let combined = |partial: semio_s_plugin_norm_compliance::ActionFactors| CombinationFactors {
        permanent_sup: partial.gamma_g_sup(),
        permanent_inf: partial.gamma_g_inf(),
        variable: partial.gamma_q_building(),
        imposed: combination_factors(psi_imposed(annex, lc.imposed_category.as_str()).unwrap_or((1.0, 1.0, 1.0)), situation),
        snow: combination_factors(partial.psi("snow").as_tuple(), situation),
        wind: if exceptional { (1.0, 1.0) } else { combination_factors(partial.psi("wind").as_tuple(), situation) },
    };
    let mut out = combine(&actions, &combined(strength));
    if [permanent, imposed, snow].iter().any(|action| action.up > 0.0) {
        let equilibrium = action_factors(annex, reliability_class, exceptional).set(semio_s_plugin_norm_compliance::action_factors::FactorSet::EquA);
        out.extend(combine(&actions, &combined(equilibrium)).into_iter().filter(|e| e.n_top < 0.0).map(|e| DesignEffects { combo_en: format!("EQU {}", e.combo_en), combo_de: format!("EQU {}", e.combo_de), ..e }));
    }
    out
}

/// 📐️ The characteristic combinations of one load case (EN 1990 6.5.3): every partial factor 1, the leading variable action whole and the others with ψ₀, with the largest and with the least vertical force.
pub fn characteristic_effects(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase) -> Vec<DesignEffects> {
    let table = action_factors(annex, semio_s_plugin_norm_compliance::ReliabilityClass::RC2, false);
    let [permanent, imposed, on_snow] = [ConcentratedAction::Permanent, ConcentratedAction::Imposed, ConcentratedAction::Snow].map(|origin| vertical_action(lc, origin));
    let wind_pa = wind_pressure_pa(lc);
    let actions = WallActions { permanent, imposed, snow: on_snow, self_weight_n: self_weight_n(wall), wind_shear_n: 0.5 * wind_pa * wall.height_m * wall.length_m, earth_shear_n: lc.h_k_earth_n.abs(), wind_pa, peaks: Vec::new() };
    let accompanying = |psi: (f64, f64, f64)| (1.0, psi.0);
    combine(&actions, &CombinationFactors { permanent_sup: 1.0, permanent_inf: 1.0, variable: 1.0, imposed: accompanying(psi_imposed(annex, lc.imposed_category.as_str()).unwrap_or((1.0, 1.0, 1.0))), snow: accompanying(table.psi("snow").as_tuple()), wind: accompanying(table.psi("wind").as_tuple()) })
}

/// 📶️ Vertical force over the reduction factor Φ at the top, middle and bottom of the wall [N]: the demand of each station in one combination. A lifted station has no resistance.
pub fn station_demands(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, effects: &DesignEffects) -> [f64; 3] {
    let phi = compression_stations(annex, wall, lc, effects).phi;
    let n = [effects.n_top, if effects.n_mid < 0.0 { effects.n_mid } else { effects.n_peak }, effects.n_bot];
    [0, 1, 2].map(|i| if n[i] < 0.0 { -n[i] / 1e-9 } else { n[i] / phi[i].max(1e-9) })
}

/// 🧱️ Whether the compression check looks at a combination: the least vertical force with full wind belongs to the lateral flexure check while tension across the bed joints may help there, and to the compression where it may not ([`tension_counts`]) or where the wall lifts off.
fn presses(annex: AnnexChoice, wall: &MasonryWall, e: &DesignEffects) -> bool {
    !e.relieving || e.n_top < 0.0 || !tension_counts(annex, wall, e.earth_n)
}

/// 🧱️ Whether the bending check of a wall may use tension across the bed joints: not under earth pressure (EN 1996-1-1 6.3.4) and not where the annex denies it ([`bed_joint_tension_counts`]).
pub fn tension_counts(annex: AnnexChoice, wall: &MasonryWall, earth_n: f64) -> bool {
    earth_n == 0.0 && bed_joint_tension_counts(annex, wall)
}

fn compressing<'a>(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, effects: &'a [DesignEffects], demand: impl Fn([f64; 3]) -> f64) -> &'a DesignEffects {
    effects
        .iter()
        .filter(|e| presses(annex, wall, e))
        .map(|e| (demand(station_demands(annex, wall, lc, e)), e))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(&effects[0], |(_, e)| e)
}

/// 🧱️ The combination with the largest compression utilisation of any station; N and its eccentricity always come from the same combination. Which combinations count says [`presses`].
pub fn governing_compression<'a>(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, effects: &'a [DesignEffects]) -> &'a DesignEffects {
    compressing(annex, wall, lc, effects, |d| d.into_iter().fold(0.0, f64::max))
}

/// 📉️ Vertical force [N] and reduction factor Φ of the section with the largest N/Φ over the load cases, their combinations and the top, middle and bottom, when a centric force `centric_n` [N] presses on the wall besides its loads; both come from the same section. `(centric_n, 1)` without a load case.
pub fn governing_section(annex: AnnexChoice, wall: &MasonryWall, default_situation: DesignSituation, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, centric_n: f64) -> (f64, f64) {
    wall.load_cases
        .iter()
        .flat_map(|lc| {
            let combinations = design_effects(annex, wall, lc, default_situation, reliability_class).into_iter().filter(|e| presses(annex, wall, e));
            combinations.flat_map(move |e| {
                let pressed = DesignEffects { n_top: e.n_top + centric_n, n_mid: e.n_mid + centric_n, n_peak: e.n_peak + centric_n, n_bot: e.n_bot + centric_n, n_centric: centric_n, ..e };
                let phi = compression_stations(annex, wall, lc, &pressed).phi;
                let n = [pressed.n_top, if pressed.n_mid < 0.0 { pressed.n_mid } else { pressed.n_peak }, pressed.n_bot];
                [0, 1, 2].map(|i| if n[i] < 0.0 { (-n[i], 0.0) } else { (n[i], phi[i]) })
            })
        })
        .max_by(|a, b| (a.0 / a.1.max(1e-9)).total_cmp(&(b.0 / b.1.max(1e-9))))
        .unwrap_or((centric_n, 1.0))
}

/// 🧱️ The combination with the largest compression utilisation at mid-height.
pub fn governing_middle<'a>(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, effects: &'a [DesignEffects]) -> &'a DesignEffects {
    compressing(annex, wall, lc, effects, |d| d[1])
}

/// 🪵️ The combination with the largest ratio of shear, declared in-plane shear included, to vertical force.
pub fn governing_shear<'a>(wall: &MasonryWall, effects: &'a [DesignEffects]) -> &'a DesignEffects {
    let ratio = |e: &DesignEffects| (e.v + wall.in_plane_shear_n.abs()) / e.n_mid.max(1.0);
    effects.iter().max_by(|a, b| ratio(a).total_cmp(&ratio(b))).unwrap_or(&effects[0])
}

/// 🌬️ The combination with the largest wind pressure; among equals the last, which has the least vertical force.
pub fn governing_lateral(effects: &[DesignEffects]) -> &DesignEffects {
    effects.iter().max_by(|a, b| a.w_pa.total_cmp(&b.w_pa)).unwrap_or(&effects[0])
}

/// 🧱️ Compression reductions and their eccentricities at the top, middle and bottom of one wall.
pub struct CompressionStations {
    pub phi: [f64; 3],
    pub phi2: f64,
    pub e_slab: f64,
    pub e_theta: f64,
    pub e_top: f64,
    pub e_bottom: f64,
    pub e_init: f64,
    pub e_hm: f64,
    pub e_k: f64,
    pub e_mk: f64,
}

/// ⚖️ Eccentricity at the wall head that governs: the declared one together with the one of the slab, at least the slab alone, so that an entry of the opposite sign cannot cancel it.
pub fn governing_eccentricity_m(declared_m: f64, slab_m: f64) -> f64 {
    (declared_m + slab_m).abs().max(slab_m.abs())
}

/// 📏️ Evaluate the compression stations used by both the wall assessment and the scene.
pub fn compression_stations(annex: AnnexChoice, wall: &MasonryWall, lc: &WallLoadCase, ge: &DesignEffects) -> CompressionStations {
    let t = wall.thickness_m;
    let e_slab = eccentricity_from_slab_bearing_m(wall);
    let e_theta = eccentricity_from_slab_rotation_m(annex, wall, lc.slab_span_m, ge.n_floor, ge.n_top.max(ge.n_mid));
    let phi2 = phi_2_slab_span(annex, lc.slab_span_m, f_k_pa(annex, wall));
    let turned = |n: f64| if ge.n_centric > 0.0 && n > 0.0 { ((n - ge.n_centric) / n).clamp(0.0, 1.0) } else { 1.0 };
    let e_top = governing_eccentricity_m(wall.eccentricity_top_m, e_slab + e_theta) * turned(ge.n_top);
    let e_bot = wall.eccentricity_bottom_m.abs() * turned(ge.n_bot);
    let h_ef = h_ef_m(annex, wall);
    let e_init = h_ef / normative_limit(&["eccentricity", "initial-divisor"]);
    let e_hm = lateral_moment_per_m(wall, ge.w_pa, earth_moment_nm(ge.earth_n, wall.height_m)) * bearing_length_m(wall) / ge.n_mid.max(1.0);
    let e_m = 0.5 * (e_top + e_bot) + e_init + e_hm;
    let e_k = creep_eccentricity_m(annex, wall, e_m);
    let e_mk = (e_m + e_k).abs().max(normative_limit(&["eccentricity", "min-ratio"]) * t);
    let phi_top = phi_i(e_top + e_init, t) * phi2;
    let phi_bot = phi_i(e_bot + e_init, t) * phi2;
    let phi_mid = phi_m(slenderness(annex, wall), e_mk, t, k_e_buckling(annex));
    CompressionStations { phi: [phi_top, phi_mid, phi_bot], phi2, e_slab, e_theta, e_top, e_bottom: e_bot, e_init, e_hm, e_k, e_mk }
}
