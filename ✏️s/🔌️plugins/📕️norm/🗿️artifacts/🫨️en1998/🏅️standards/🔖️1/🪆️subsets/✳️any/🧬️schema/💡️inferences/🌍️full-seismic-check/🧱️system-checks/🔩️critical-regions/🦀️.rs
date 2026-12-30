//! 🔩 Critical region checks of the ductile RC beams and columns of one building (EN 1998-1 5.4.3 DCM, 5.5.3 DCH): critical region length, hoop diameter and spacing, restrained bar spacing, the confinement α·ω_wd and the total longitudinal ratio ρ_tot. See [`super`] and [`critical_region`].

use super::*;
use semio_s_artifact_norm_en1998_model::{DuctilityClass, En1998CriticalRegion, MemberKind, StructuralMaterial};
use semio_s_artifact_norm_en1998_schema::critical_region::{self, Detailing};
use semio_s_plugin_norm_compliance::{drain_ndp_reads, CheckBuilder, CheckStatus, QuantityKind};

/// 🔩 Largest hoop spacing s ≤ `spacing` for which `ok` holds, found by bisection in [1 mm, `spacing`]; `None` when even 1 mm does not reach it. `ok` must be monotone: true for small spacings.
fn largest_spacing(spacing: f64, ok: impl Fn(f64) -> bool) -> Option<f64> {
    if !ok(0.001) {
        return None;
    }
    let (mut low, mut high) = (0.001, spacing);
    for _ in 0..48 {
        let mid = 0.5 * (low + high);
        if ok(mid) { low = mid } else { high = mid }
    }
    Some(low)
}

fn area(m2: f64) -> Quantity {
    Quantity::new(QuantityKind::Area, m2)
}

fn clause_of(d: &Detailing, class: DuctilityClass) -> &'static str {
    match (d.column, class) {
        (true, DuctilityClass::Dch) => "5.5.3.2.2",
        (true, _) => "5.4.3.2.2",
        (false, DuctilityClass::Dch) => "5.5.3.1.3",
        (false, _) => "5.4.3.1.2",
    }
}

/// 🔩 Checks every critical region of the building against the strictest ductility class of its systems; a region of a missing, non-RC or wall member is reported as a failed reference, a region of a DCL system is not checked.
pub fn check_critical_regions(document: &En1998Snapshot, annex: AnnexChoice, report: &mut CheckReport, building: &semio_s_artifact_norm_en1998_model::En1998Building, bid: &str, systems: &[semio_s_artifact_norm_en1998_model::En1998System], t1: &part_1::Periods, tc: f64, demand_ndps: &[&'static str]) {
    let Some(governing) = critical_region::governing_system(systems, t1, tc) else { return };
    let class = governing.class;
    for r in document.critical_regions.iter().filter(|r| r.building_id == bid) {
        let path = id_sel("criticalRegions", &r.id);
        let subject = |field: &str| SubjectRef::new(bid, format!("{path}.{field}"), lc(&r.id, &r.id));
        let id = |name: &str| format!("en1998.1.{bid}.region.{}.{name}", r.id);
        let need = |field: &str, en: &str, de: &str, value: f64| Need::new(bid, &path, field, en, de, value);
        let Some(member) = building.members.iter().find(|m| m.id == r.member_id && m.material == StructuralMaterial::Rc) else {
            report.push(
                CheckResult::assess(id("member"), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "5.4.3"), subject("memberId"), lc("Critical region refers to an RC member (not checked otherwise)", "Kritischer Bereich verweist auf ein Stahlbetonbauteil (sonst nicht geprüft)"))
                    .informative(q_dim(0.0))
                    .annex(annex)
                    .explanation(lc(&format!("Member {} is not an RC member of building {bid}", r.member_id), &format!("Bauteil {} ist kein Stahlbetonbauteil des Gebäudes {bid}", r.member_id)))
                    .build(),
            );
            continue;
        };
        let _ = drain_ndp_reads();
        let Some(d) = critical_region::detail(r, member.role, class, governing.q0, governing.t1_s, tc, annex) else {
            if matches!(member.role, MemberKind::Beam | MemberKind::Column) {
                let check = CheckResult::assess(id("length"), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", "5.4.3"), subject("sectionWidthM"), lc("Critical region length l_cr", "Länge des kritischen Bereichs l_cr"));
                let section = [
                    need("sectionWidthM", "section width b_c", "Querschnittsbreite b_c", r.section_width_m),
                    need("sectionDepthM", "section depth h_c", "Querschnittshöhe h_c", r.section_depth_m),
                    need("coreWidthM", "width b_0 of the confined core", "Breite b_0 des umschnürten Kerns", r.core_width_m),
                    need("coreDepthM", "depth h_0 of the confined core", "Höhe h_0 des umschnürten Kerns", r.core_depth_m),
                ];
                if !section.iter().all(Need::is_met) {
                    report.push(require(check, &section).annex(annex).build());
                }
            }
            continue;
        };
        let ndps = drain_ndp_reads();
        let clause = clause_of(&d, class);
        let start = |name: &str, title: LocalizedCopy, field: &str| -> CheckBuilder {
            CheckResult::assess(id(name), "DIN EN 1998-1", ClauseId::new("EN 1998-1", "1", clause), subject(field), title).annex(annex).ndps(&ndps)
        };
        let mut length = start("length", lc("Critical region length l_cr", "Länge des kritischen Bereichs l_cr"), "hoopedLengthM")
            .minimum(q_len(r.hooped_length_m), q_len(d.critical_length_m))
            .explanation(lc(
                &format!("hoops over {:.3} m, l_cr = {:.3} m{}", r.hooped_length_m, d.critical_length_m, if d.whole_height { " (whole clear length, l_cl/h_c below the limit)" } else { "" }),
                &format!("Bügel auf {} m, l_cr = {} m{}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", r.hooped_length_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.critical_length_m)), if d.whole_height { " (ganze lichte Länge, l_cl/h_c unter der Grenze)" } else { "" }),
            ));
        if r.hooped_length_m + 1e-12 < d.critical_length_m {
            length = length.remedy(Remedy::at_least(subject("hoopedLengthM"), q_len(r.hooped_length_m), q_len(d.critical_length_m), lc(&format!("Provide the hoops over at least l_cr = {:.3} m.", d.critical_length_m), &format!("Bügel auf mindestens l_cr = {} m anordnen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.critical_length_m))))));
        } else if d.column {
            length = open(length, &[need("clearLengthM", "clear length l_cl of the column", "lichte Länge l_cl der Stütze", r.clear_length_m)]);
        }
        report.push(length.build());
        let mut diameter = start("hoopDiameter", lc("Hoop diameter d_bw", "Bügeldurchmesser d_bw"), "hoopDiameterM")
            .minimum(q_len(r.hoop_diameter_m), q_len(d.hoop_diameter_min_m))
            .explanation(lc(&format!("d_bw = {:.1} mm, required at least {:.1} mm", r.hoop_diameter_m * 1000.0, d.hoop_diameter_min_m * 1000.0), &format!("d_bw = {} mm, erforderlich mindestens {} mm", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", r.hoop_diameter_m * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d.hoop_diameter_min_m * 1000.0)))));
        if r.hoop_diameter_m + 1e-12 < d.hoop_diameter_min_m {
            diameter = diameter.remedy(Remedy::at_least(subject("hoopDiameterM"), q_len(r.hoop_diameter_m), q_len(d.hoop_diameter_min_m), lc(&format!("Use hoops of at least {:.1} mm.", d.hoop_diameter_min_m * 1000.0), &format!("Bügel von mindestens {} mm verwenden.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", d.hoop_diameter_min_m * 1000.0))))));
        } else if d.column && class == DuctilityClass::Dch {
            diameter = open(diameter, &[need("longitudinalBarMaxDiameterM", "largest longitudinal bar diameter", "größter Längsstabdurchmesser", r.longitudinal_bar_max_diameter_m)]);
        }
        report.push(diameter.build());
        let spacing_need = need("hoopSpacingM", "hoop spacing s", "Bügelabstand s", r.hoop_spacing_m);
        if !spacing_need.is_met() {
            report.push(require(start("hoopSpacing", lc("Hoop spacing s", "Bügelabstand s"), "hoopSpacingM"), &[spacing_need.clone()]).build());
        }
        if d.column {
            let bars = [need("restrainedBarCount", "number of restrained longitudinal bars", "Anzahl der gehaltenen Längsstäbe", r.restrained_bar_count)];
            if !bars[0].is_met() {
                report.push(require(start("barSpacing", lc("Spacing of restrained longitudinal bars", "Abstand der gehaltenen Längsstäbe"), "restrainedBarSpacingM"), &bars).build());
            }
            let steel = [need("longitudinalSteelAreaM2", "longitudinal steel area A_sl", "Längsbewehrung A_sl", r.longitudinal_steel_area_m2)];
            if !steel[0].is_met() {
                report.push(require(start("rhoTot", lc("Total longitudinal reinforcement ratio ρ_tot", "Gesamter Längsbewehrungsgrad ρ_tot"), "longitudinalSteelAreaM2"), &steel).build());
            }
            let hoops = [
                spacing_need,
                need("hoopDiameterM", "hoop diameter d_bw", "Bügeldurchmesser d_bw", r.hoop_diameter_m),
                need("concreteDesignStrengthMpa", "design concrete strength f_cd", "Bemessungsbetonfestigkeit f_cd", r.concrete_design_strength_mpa),
                need("hoopDesignYieldMpa", "design yield strength f_ywd of the hoops", "Bemessungsstreckgrenze f_ywd der Bügel", r.hoop_design_yield_mpa),
                need("steelDesignYieldMpa", "design yield strength f_yd of the bars", "Bemessungsstreckgrenze f_yd der Stäbe", r.steel_design_yield_mpa),
            ];
            if !hoops.iter().all(Need::is_met) {
                report.push(require(start("confinement", lc("Confinement α·ω_wd of the critical region", "Umschnürung α·ω_wd des kritischen Bereichs"), "hoopSpacingM"), &hoops).build());
            }
            if r.axial_force_n == 0.0 {
                report.push(confirm(start("nuD", lc("Normalised axial force ν_d", "Bezogene Normalkraft ν_d"), "axialForceN"), &[need("axialForceN", "design axial force N_Ed of the column", "Bemessungsnormalkraft N_Ed der Stütze", 0.0)]).build());
            }
        }
        if r.hoop_spacing_m > 0.0 {
            let mut spacing = start("hoopSpacing", lc("Hoop spacing s", "Bügelabstand s"), "hoopSpacingM")
                .utilization(q_len(r.hoop_spacing_m), floor_limit(q_len(d.hoop_spacing_max_m)))
                .explanation(lc(&format!("s = {:.0} mm, allowed at most {:.0} mm", r.hoop_spacing_m * 1000.0, d.hoop_spacing_max_m * 1000.0), &format!("s = {:.0} mm, zulässig höchstens {:.0} mm", r.hoop_spacing_m * 1000.0, d.hoop_spacing_max_m * 1000.0)));
            if r.hoop_spacing_m > d.hoop_spacing_max_m + 1e-12 {
                spacing = spacing.remedy(Remedy::at_most(subject("hoopSpacingM"), q_len(r.hoop_spacing_m), q_len(d.hoop_spacing_max_m), lc(&format!("Reduce the hoop spacing to at most {:.0} mm.", d.hoop_spacing_max_m * 1000.0), &format!("Bügelabstand auf höchstens {:.0} mm verringern.", d.hoop_spacing_max_m * 1000.0))));
            }
            report.push(spacing.build());
        }
        if r.restrained_bar_count > 0.0 {
            let mut bars = start("barSpacing", lc("Spacing of restrained longitudinal bars", "Abstand der gehaltenen Längsstäbe"), "restrainedBarSpacingM")
                .utilization(q_len(r.restrained_bar_spacing_m), floor_limit(q_len(d.bar_spacing_max_m)))
                .explanation(lc(&format!("b_i = {:.0} mm, allowed at most {:.0} mm", r.restrained_bar_spacing_m * 1000.0, d.bar_spacing_max_m * 1000.0), &format!("b_i = {:.0} mm, zulässig höchstens {:.0} mm", r.restrained_bar_spacing_m * 1000.0, d.bar_spacing_max_m * 1000.0)));
            if r.restrained_bar_spacing_m > d.bar_spacing_max_m + 1e-12 {
                bars = bars.remedy(Remedy::at_most(subject("restrainedBarSpacingM"), q_len(r.restrained_bar_spacing_m), q_len(d.bar_spacing_max_m), lc(&format!("Engage the longitudinal bars at most {:.0} mm apart with hoops or cross-ties.", d.bar_spacing_max_m * 1000.0), &format!("Längsstäbe im Abstand von höchstens {:.0} mm durch Bügel oder Zwischenbügel halten.", d.bar_spacing_max_m * 1000.0))));
            }
            report.push(require(bars, &[need("restrainedBarSpacingM", "spacing b_i of the restrained bars", "Abstand b_i der gehaltenen Stäbe", r.restrained_bar_spacing_m)]).build());
        }
        if d.nu_d.is_finite() && d.nu_d_max.is_finite() && r.axial_force_n != 0.0 {
            let mut axial = start("nuD", lc("Normalised axial force ν_d", "Bezogene Normalkraft ν_d"), "axialForceN")
                .utilization(q_dim(d.nu_d.max(0.0)), floor_limit(q_dim(d.nu_d_max)))
                .explanation(lc(&format!("ν_d = N_Ed/(A_c f_cd) = {:.3}, allowed at most {:.2}", d.nu_d, d.nu_d_max), &format!("ν_d = N_Ed/(A_c f_cd) = {}, zulässig höchstens {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.nu_d)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", d.nu_d_max)))));
            if d.nu_d > d.nu_d_max + 1e-12 {
                let n = d.nu_d_max * r.section_width_m * r.section_depth_m * r.concrete_design_strength_mpa * 1.0e6;
                axial = axial.remedy(Remedy::at_most(subject("axialForceN"), q_force(r.axial_force_n), q_force(n), lc(&format!("Reduce the design axial force to at most {:.0} kN or enlarge the section.", n / 1000.0), &format!("Bemessungs-Normalkraft auf höchstens {:.0} kN senken oder den Querschnitt vergrößern.", n / 1000.0))));
            }
            report.push(axial.build());
        }
        if d.omega_wd.is_finite() && d.confinement_required.is_finite() {
            let provided = d.alpha * d.omega_wd;
            let reach = |s: f64| {
                let probe = En1998CriticalRegion { hoop_spacing_m: s, ..r.clone() };
                critical_region::alpha_n(probe.restrained_bar_count, probe.restrained_bar_spacing_m, probe.core_width_m, probe.core_depth_m) * critical_region::alpha_s(s, probe.core_width_m, probe.core_depth_m) * critical_region::omega_wd(&probe)
            };
            let mut confinement = start("confinement", lc("Confinement α·ω_wd of the critical region", "Umschnürung α·ω_wd des kritischen Bereichs"), "hoopSpacingM")
                .ndps(&ndps_ending(demand_ndps, &[".tc"]))
                .ndps(&period_ndps(building))
                .minimum(q_dim(provided), q_dim(d.confinement_required))
                .explanation(lc(
                    &format!("α·ω_wd = {:.3}·{:.3} = {provided:.3}, required ≥ 30·μ_φ·ν_d·ε_sy,d·b_c/b_0 − 0.035 = {:.3} (μ_φ {:.2} for q₀·αu/α1 = {:.2} at T₁ = {:.3} s, the most demanding system; ν_d {:.3}, ε_sy,d {:.5}; α_n {:.3}, α_s {:.3})", d.alpha, d.omega_wd, d.confinement_required, d.mu_phi, governing.q0, governing.t1_s, d.nu_d, d.eps_sy_d, d.alpha_n, d.alpha_s),
                    &format!("α·ω_wd = {}·{} = {}, erforderlich ≥ 30·μ_φ·ν_d·ε_sy,d·b_c/b_0 − 0,035 = {} (μ_φ {} für q₀·αu/α1 = {} bei T₁ = {} s, dem anspruchsvollsten System; ν_d {}, ε_sy,d {}; α_n {}, α_s {})", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.alpha)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.omega_wd)), semio_s_plugin_norm_compliance::german_number(format_args!("{provided:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.confinement_required)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", d.mu_phi)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", governing.q0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", governing.t1_s)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.nu_d)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", d.eps_sy_d)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.alpha_n)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.alpha_s))),
                ));
            if provided + 1e-12 < d.confinement_required {
                confinement = match largest_spacing(r.hoop_spacing_m, |s| reach(s) >= d.confinement_required) {
                    Some(s) => confinement.remedy(Remedy::at_most(subject("hoopSpacingM"), q_len(r.hoop_spacing_m), q_len(s), lc(&format!("Reduce the hoop spacing to at most {:.0} mm to reach the required confinement.", s * 1000.0), &format!("Bügelabstand auf höchstens {:.0} mm verringern, um die erforderliche Umschnürung zu erreichen.", s * 1000.0)))),
                    None => {
                        let bar = r.hoop_diameter_m * (d.confinement_required / provided).sqrt();
                        confinement.remedy(Remedy::at_least(subject("hoopDiameterM"), q_len(r.hoop_diameter_m), q_len(bar), lc(&format!("Use hoops of at least {:.1} mm to reach the required confinement (ω_wd grows with d_bw²).", bar * 1000.0), &format!("Bügel von mindestens {} mm verwenden, um die erforderliche Umschnürung zu erreichen (ω_wd wächst mit d_bw²).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", bar * 1000.0))))))
                    }
                };
            }
            report.push(confinement.build());
            if d.omega_wd_min > 0.0 {
                let mut minimum = start("omegaWdMin", lc("Mechanical volumetric ratio ω_wd of the hoops", "Mechanischer Bügelbewehrungsgrad ω_wd"), "hoopSpacingM")
                    .minimum(q_dim(d.omega_wd), q_dim(d.omega_wd_min))
                    .explanation(lc(&format!("ω_wd = {:.3}, required ≥ {:.3}", d.omega_wd, d.omega_wd_min), &format!("ω_wd = {}, erforderlich ≥ {}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.omega_wd)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", d.omega_wd_min)))));
                if d.omega_wd + 1e-12 < d.omega_wd_min {
                    let s = r.hoop_spacing_m * d.omega_wd / d.omega_wd_min;
                    minimum = minimum.remedy(Remedy::at_most(subject("hoopSpacingM"), q_len(r.hoop_spacing_m), q_len(s), lc(&format!("Reduce the hoop spacing to at most {:.0} mm.", s * 1000.0), &format!("Bügelabstand auf höchstens {:.0} mm verringern.", s * 1000.0))));
                }
                report.push(minimum.build());
            }
        }
        if d.rho_tot.is_finite() && r.longitudinal_steel_area_m2 > 0.0 {
            let gross = r.section_width_m * r.section_depth_m;
            let mut rho = start("rhoTot", lc("Total longitudinal reinforcement ratio ρ_tot", "Gesamter Längsbewehrungsgrad ρ_tot"), "longitudinalSteelAreaM2")
                .utilization(q_dim(d.rho_tot), q_dim(if d.rho_tot < d.rho_min { d.rho_min } else { d.rho_max }))
                .explanation(lc(&format!("ρ_tot = A_sl/(b_c h_c) = {:.4} over all longitudinal bars, limits [{:.4}, {:.4}]", d.rho_tot, d.rho_min, d.rho_max), &format!("ρ_tot = A_sl/(b_c h_c) = {} über alle Längsstäbe, Grenzen [{}; {}]", semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", d.rho_tot)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", d.rho_min)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.4}", d.rho_max)))));
            if d.rho_tot + 1e-12 < d.rho_min {
                rho = rho.status(CheckStatus::Fail).remedy(Remedy::at_least(subject("longitudinalSteelAreaM2"), area(r.longitudinal_steel_area_m2), area(d.rho_min * gross), lc(&format!("Increase the longitudinal steel area to at least {:.5} m².", d.rho_min * gross), &format!("Längsbewehrungsfläche auf mindestens {} m² erhöhen.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", d.rho_min * gross))))));
            } else if d.rho_tot > d.rho_max + 1e-12 {
                rho = rho.status(CheckStatus::Fail).remedy(Remedy::at_most(subject("longitudinalSteelAreaM2"), area(r.longitudinal_steel_area_m2), area(d.rho_max * gross), lc(&format!("Reduce the longitudinal steel area to at most {:.5} m².", d.rho_max * gross), &format!("Längsbewehrungsfläche auf höchstens {} m² senken.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.5}", d.rho_max * gross))))));
            }
            report.push(rho.build());
        }
    }
}
