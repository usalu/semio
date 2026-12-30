//! 🧮️ Annex A strengthening cases for the existing concrete member.

use super::{Inputs, Outcome, Row};
use crate::retrofit::{concrete_jacket, SpliceClamp, SteelJacket};
use semio_s_plugin_norm_compliance::{CheckStatus, LocalizedCopy, QuantityKind, Refusal};

#[path = "frp-end-lap.rs"]
mod frp_end_lap;

pub fn concrete(q: &Inputs<'_>) -> Outcome {
    if q.t("retrofit_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.concrete-jacket.basis", &["retrofit_basis"], "Confirm the composite section and the materials according to EN 1998-3, A.4.2.2", "Den zusammengesetzten Querschnitt und die Werkstoffe nach EN 1998-3, A.4.2.2, bestätigen"));
    }
    let [shear, moment, yield_rotation, ultimate_rotation] = concrete_jacket(q.n("retrofit_shear")?, q.n("retrofit_moment")?, q.n("retrofit_yield_rotation")?, q.n("retrofit_ultimate_rotation")?)
        .ok_or_else(|| q.refuse("en1998.concrete-jacket.values", &["retrofit_shear", "retrofit_moment", "retrofit_yield_rotation", "retrofit_ultimate_rotation"], &[], "Enter resistances above zero and an ultimate rotation that is not smaller than the yield rotation", "Widerstände über null und eine Grenzrotation angeben, die nicht kleiner als die Fließrotation ist"))?;
    let info = |key, en, de, kind, value, equation| Row::new(key, en, de, kind, value, 0.0, equation).status(CheckStatus::Info);
    Ok(vec![
        info("shear", "Adjusted shear resistance before the overall factor", "Angepasster Schubwiderstand vor dem Gesamtbeiwert", QuantityKind::Force, shear, format!("VR* = 0.90 VR = {shear:.3} N")),
        info("moment", "Adjusted yield moment", "Angepasstes Fließmoment", QuantityKind::Moment, moment, format!("My* = My = {moment:.3} N·m")),
        info("yield", "Adjusted yield chord rotation", "Angepasste Sehnenrotation beim Fließen", QuantityKind::Dimensionless, yield_rotation, format!("θy* = 1.05 θy = {yield_rotation:.6} rad")),
        info("ultimate", "Adjusted ultimate chord rotation before the overall factor", "Angepasste Grenzsehnenrotation vor dem Gesamtbeiwert", QuantityKind::Dimensionless, ultimate_rotation, format!("θu* = θu = {ultimate_rotation:.6} rad")),
    ])
}

pub fn steel(q: &Inputs<'_>) -> Outcome {
    if q.t("retrofit_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.steel-jacket.basis", &["retrofit_basis"], "Confirm that the steel jacket stays elastic according to EN 1998-3, A.4.3.2", "Bestätigen, dass der Stahlmantel nach EN 1998-3, A.4.3.2, elastisch bleibt"));
    }
    let contribution = SteelJacket {
        depth_m: q.n("jacket_depth")?,
        thickness_m: q.n("jacket_thickness")?,
        width_spacing_ratio: q.n("jacket_width_ratio")?,
        strut_deg: q.n("jacket_strut_angle")?,
        strap_deg: q.n("jacket_strap_angle")?,
        design_yield_pa: q.n("jacket_design_strength")?,
    }.shear_contribution_n().ok_or_else(|| q.refuse("en1998.steel-jacket.values", &["jacket_depth", "jacket_thickness", "jacket_width_ratio", "jacket_strut_angle", "jacket_strap_angle", "jacket_design_strength"], &[], "Enter valid dimensions, angles and a design steel strength above zero for the jacket", "Gültige Abmessungen und Winkel sowie eine Bemessungsfestigkeit des Mantelstahls über null angeben"))?;
    Ok(vec![Row::new("shear-addition", "Additive shear resistance of the jacket", "Zusätzlicher Schubwiderstand des Stahlmantels", QuantityKind::Force,
        contribution, 0.0, format!("Vj = 0.5 h (2 tj b/s) fy,j,d (cot θ + cot β) sin β = {contribution:.3} N")).status(CheckStatus::Info)])
}

pub fn splice(q: &Inputs<'_>) -> Outcome {
    let location = q.t("jacket_splice_location")?;
    if location == "unconfirmed" {
        return Err(Refusal::new("en1998.jacket-splice.location", &["jacket_splice_location"], "Select where the lap splice is and confirm the bolt layout", "Die Lage des Übergreifungsstoßes wählen und die Schraubenanordnung bestätigen"));
    }
    let clamp = SpliceClamp {
        splice_m: q.n("jacket_splice_length")?,
        jacket_m: q.n("jacket_length")?,
        near_rows: q.n("jacket_bolts_near")?,
        far_rows: q.n("jacket_bolts_far")?,
        at_column_base: location != "away",
        base_pattern_confirmed: location == "base-confirmed",
    };
    let length = clamp.jacket_m;
    let (minimum, passed) = clamp.evaluate().ok_or_else(|| q.refuse("en1998.jacket-splice.values", &["jacket_splice_length", "jacket_length"], &["jacket_bolts_near", "jacket_bolts_far"], "Enter lengths above zero and whole numbers of bolt rows for each face", "Längen über null und ganze Zahlen von Schraubenreihen je Seite angeben"))?;
    Ok(vec![Row::new("clamping", "Jacket length and clamping bolt layout", "Mantellänge und Anordnung der Klemmschrauben", QuantityKind::Length,
        minimum, length, format!("Lj,min = 1.50 lsplice = {minimum:.6} m. Lj = {length:.6} m.")).status(if passed { CheckStatus::Pass } else { CheckStatus::Fail })])
}

pub fn frp_shear(q: &Inputs<'_>) -> Outcome {
    use crate::retrofit::frp_shear::{circular_shear_n, Arrangement, FrpRectangular, Layout};
    if q.t("frp_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.frp-shear.basis", &["frp_basis"], "Confirm the detail of the fibre reinforcement and the shear resistances of the concrete", "Das Detail der Faserverbundverstärkung und die Schubwiderstände des Betons bestätigen"));
    }
    let t = q.n("frp_thickness")?;
    let modulus = q.n("frp_modulus")?;
    let configuration = q.t("frp_configuration")?;
    let mut rows = Vec::new();
    let contribution = if configuration == "circular" {
        circular_shear_n(q.n("frp_diameter")?, t, modulus).ok_or_else(|| q.refuse("en1998.frp-shear.circular", &["frp_diameter", "frp_thickness", "frp_modulus"], &[], "Enter a diameter, a thickness and a modulus above zero", "Durchmesser, Dicke und Elastizitätsmodul über null angeben"))?
    } else {
        let arrangement = match configuration {
            "closed" => Arrangement::Closed { corner_radius_mm: q.n("frp_radius")?, web_width_mm: q.n("frp_web_width")?, ultimate_mpa: q.n("frp_ultimate")? },
            "u" => Arrangement::OpenU,
            "side" => Arrangement::Sides,
            _ => return Err(Refusal::new("en1998.frp-shear.configuration", &["frp_configuration"], "Select how the fibre reinforcement surrounds the member", "Wählen, wie die Faserverbundverstärkung das Bauteil umschließt")),
        };
        let mut above_zero = vec!["frp_depth", "frp_thickness", "frp_strut_angle", "frp_fibre_angle", "frp_modulus", "frp_concrete_tensile", "frp_debonding_factor"];
        let from_zero: &[&str] = if configuration == "closed" { &["frp_radius"] } else { &[] };
        above_zero.extend(if configuration == "closed" { &["frp_web_width", "frp_ultimate"][..] } else { &[] });
        above_zero.extend(if q.t("frp_layout")? == "strips" { &["frp_strip_width", "frp_strip_spacing"][..] } else { &["frp_web_height"] });
        let layout = match q.t("frp_layout")? {
            "strips" => Layout::Strips { width_mm: q.n("frp_strip_width")?, spacing_mm: q.n("frp_strip_spacing")? },
            "sheet" => Layout::Sheet { web_height_mm: q.n("frp_web_height")? },
            _ => return Err(Refusal::new("en1998.frp-shear.layout", &["frp_layout"], "Select strips or a continuous sheet", "Streifen oder durchgehendes Gelege wählen")),
        };
        let rect = FrpRectangular {
            depth_mm: q.n("frp_depth")?, thickness_mm: t, strut_deg: q.n("frp_strut_angle")?, fibre_deg: q.n("frp_fibre_angle")?,
            modulus_mpa: modulus, tensile_mpa: q.n("frp_concrete_tensile")?, debonding_factor: q.n("frp_debonding_factor")?,
            arrangement, layout,
        }.evaluate().ok_or_else(|| q.refuse("en1998.frp-shear.values", &above_zero, from_zero, "Enter valid dimensions, angles, bond values and material values of the fibre reinforcement", "Gültige Abmessungen, Winkel, Verbundwerte und Werkstoffwerte der Faserverbundverstärkung angeben"))?;
        rows.push(Row::new("bond", "Effective bond length", "Wirksame Verbundlänge", QuantityKind::Length, rect.bond_length_mm / 1000.0, 0.0,
            format!("Le = {:.4} mm", rect.bond_length_mm)).status(CheckStatus::Info));
        rows.push(Row::new("effective", "Effective design debonding strength", "Wirksame Bemessungs-Ablösefestigkeit", QuantityKind::Stress, rect.effective_mpa * 1e6, 0.0,
            format!("ffdd,e = {:.4} MPa", rect.effective_mpa)).status(CheckStatus::Info));
        rect.shear_n
    };
    let existing = q.n("frp_existing")?;
    let web = q.n("frp_web_cap")?;
    let demand = q.n("frp_demand")?;
    let member = q.t("frp_member")?;
    if configuration == "circular" && member != "column" {
        return Err(Refusal::new("en1998.frp-shear.circular-member", &["frp_member", "frp_configuration"], "Select a column as the member, or another configuration: the circular section applies to columns only", "Als Bauteil eine Stütze oder eine andere Anordnung wählen: der Kreisquerschnitt gilt nur für Stützen"));
    }
    let needs_cyclic = match member {
        "wall" => true,
        "column" => {
            let ratio = q.n("frp_shear_span")?;
            if !ratio.is_finite() || ratio <= 0.0 {
                return Err(Refusal::new("en1998.frp-shear.span-ratio", &["frp_shear_span"], "Enter a shear span ratio of the column above zero", "Eine Schubschlankheit der Stütze über null angeben"));
            }
            ratio <= 2.0
        }
        "beam" => false,
        _ => return Err(Refusal::new("en1998.frp-shear.member", &["frp_member"], "Select the member type: beam, column or wall", "Die Bauteilart wählen: Balken, Stütze oder Wand")),
    };
    let cyclic = if needs_cyclic { q.n("frp_cyclic_cap")? } else { web };
    if ![existing, demand].into_iter().all(|x| x.is_finite() && x >= 0.0) || ![web, cyclic].into_iter().all(|x| x.is_finite() && x > 0.0) {
        return Err(q.refuse("en1998.frp-shear.forces", &if needs_cyclic { vec!["frp_web_cap", "frp_cyclic_cap"] } else { vec!["frp_web_cap"] }, &["frp_existing", "frp_demand"], "Enter a shear force and a resistance that are not negative and limits of web crushing above zero", "Eine Querkraft und einen Widerstand, die nicht negativ sind, sowie Grenzwerte des Stegdruckbruchs über null angeben"));
    }
    let capacity = (existing + contribution).min(web).min(cyclic);
    rows.push(Row::new("frp", "Shear contribution of FRP", "Querkraftanteil der Faserverbundverstärkung", QuantityKind::Force, contribution, 0.0,
        format!("VRd,f = {contribution:.3} N")).status(CheckStatus::Info));
    rows.push(Row::new("total-shear", "Shear demand against the capped resistance", "Bemessungsquerkraft gegen den begrenzten Widerstand", QuantityKind::Force, demand, capacity,
        format!("min({existing:.3} + {contribution:.3}, {web:.3}, {cyclic:.3}) = {capacity:.3} N")));
    Ok(rows)
}

/// 🧮️ Applied FRP confinement pressure, without assessing deformation capacity.
pub fn confinement(q: &Inputs<'_>) -> Outcome {
    use crate::retrofit::frp_confinement::{pressure, Section};
    if q.t("conf_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.confinement.basis", &["conf_basis"], "Confirm the full wrap and the strain used", "Die vollständige Umschnürung und die angesetzte Dehnung bestätigen"));
    }
    let section = match q.t("conf_section")? {
        "circular" => Section::Circular { diameter: q.n("conf_diameter")? },
        "rectangular" => Section::Rectangular { width: q.n("conf_width")?, height: q.n("conf_height")?, radius: q.n("conf_radius")? },
        _ => return Err(Refusal::new("en1998.confinement.section", &["conf_section"], "Select a circular or a rounded rectangular section", "Einen kreisförmigen oder einen rechteckigen Querschnitt mit gerundeten Ecken wählen")),
    };
    let mut above_zero = vec!["conf_thickness", "conf_modulus", "conf_strain", "conf_ultimate"];
    above_zero.extend(if q.t("conf_section")? == "circular" { &["conf_diameter"][..] } else { &["conf_width", "conf_height", "conf_radius"] });
    let value = pressure(section, q.n("conf_thickness")?, q.n("conf_modulus")?, q.n("conf_strain")?, q.n("conf_ultimate")?, q.n("conf_gap")?)
        .ok_or_else(|| q.refuse("en1998.confinement.values", &above_zero, &["conf_gap"], "Enter valid section dimensions, material values, a valid strain and a valid clear gap between the strips", "Gültige Querschnittsabmessungen, Werkstoffwerte, Dehnung und einen gültigen lichten Streifenabstand angeben"))?;
    Ok(vec![Row::new("pressure", "Applied FRP confinement pressure (not a deformation-capacity assessment)", "Umschnürungsdruck des Faserverbunds (kein Nachweis der Verformungskapazität)", QuantityKind::Pressure, value * 1e6, 0.0,
        format!("fl = {value:.6} MPa; EN 1998-3 A.4.4.3(3)–(5)")).status(CheckStatus::Info)])
}

/// 🧮️ FRP contribution to the cyclic shear reinforcement term of a wrapped plastic hinge.
pub fn cyclic_frp(q: &Inputs<'_>) -> Outcome {
    use crate::retrofit::frp_cyclic_shear::HingeWrap;
    if q.t("cyclic_frp_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.cyclic-frp.basis", &["cyclic_frp_basis"], "Confirm the plastic hinge and that it is fully wrapped", "Das plastische Gelenk und seine vollständige Umschnürung bestätigen"));
    }
    let hinge = HingeWrap {
        width: q.n("cyclic_frp_width")?, height: q.n("cyclic_frp_height")?, effective_depth: q.n("cyclic_frp_depth")?,
        wrap_length: q.n("cyclic_frp_length")?, thickness: q.n("cyclic_frp_thickness")?,
        ultimate_strength: q.n("cyclic_frp_ultimate")?, partial_factor: q.n("cyclic_frp_factor")?,
    };
    let value = hinge.contribution_n().ok_or_else(|| q.refuse("en1998.cyclic-frp.values", &["cyclic_frp_width", "cyclic_frp_height", "cyclic_frp_depth", "cyclic_frp_length", "cyclic_frp_thickness", "cyclic_frp_ultimate", "cyclic_frp_factor"], &[], "Enter values above zero; the wrap must be at least as long as the member is deep", "Werte über null angeben; die Umschnürung muss mindestens so lang sein, wie das Bauteil hoch ist"))?;
    Ok(vec![Row::new("frp-cyclic-contribution", "FRP contribution to cyclic shear reinforcement (not total resistance)", "Faserverbundanteil an der zyklischen Schubbewehrung (kein Gesamtwiderstand)", QuantityKind::Force, value, 0.0,
        format!("Vw,f = 0.5 (2 tf / bw) bw d (fu,f / γfd) = {value:.3} N; EN 1998-3 A.4.4.2(9)")).status(CheckStatus::Info)])
}

/// 🧾️ Reports the documented jacket contribution; the associated assessment computes total shear.
pub fn assessment_frp(q: &Inputs<'_>) -> Outcome {
    for key in ["frp_assessment_id", "frp_member_ref", "frp_source"] {
        if q.t(key).unwrap_or("").trim().is_empty() { return Err(Refusal::new("en1998.assessment-frp.source", &[key], "This entry of the retrofit is missing: {label}", "Diese Angabe zur Ertüchtigung fehlt: {label}")); }
    }
    cyclic_frp(q)
}

/// 🧮️ Required FRP confinement pressure for the entered curvature ductility ratio.
pub fn confinement_demand(q: &Inputs<'_>) -> Outcome {
    use crate::retrofit::frp_confinement_demand::ConfinementDemand;
    if q.t("conf_demand_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.confinement-demand.basis", &["conf_demand_basis"], "Confirm the curvature ductilities and the material values", "Die Krümmungsduktilitäten und die Werkstoffwerte bestätigen"));
    }
    let demand = ConfinementDemand {
        target: q.n("conf_target_ductility")?, available: q.n("conf_available_ductility")?, concrete_mean_mpa: q.n("conf_concrete_mean")?,
        confidence: q.n("conf_confidence")?, concrete_strain: q.n("conf_concrete_strain")?, adopted_strain: q.n("conf_jacket_strain")?,
        ultimate_strain: q.n("conf_fibre_strain")?,
    };
    let value = demand.pressure_mpa().ok_or_else(|| q.refuse("en1998.confinement-demand.values", &["conf_target_ductility", "conf_available_ductility", "conf_concrete_mean", "conf_confidence", "conf_concrete_strain", "conf_jacket_strain", "conf_fibre_strain"], &[], "Enter values above zero; the strain used for the jacket must be below the ultimate strain of the fibres", "Werte über null angeben; die angesetzte Dehnung der Umschnürung muss unter der Bruchdehnung der Fasern liegen"))?;
    Ok(vec![Row::new("required-confinement", "Required FRP confinement pressure (not a deformation-capacity assessment)", "Erforderlicher Faserverbund-Umschnürungsdruck (kein Nachweis der Verformungskapazität)", QuantityKind::Pressure, value * 1e6, 0.0,
        format!("fl = 0.4 (μtarget / μavailable)² (fc,mean / CF) εcu² / εju^1.5 = {value:.6} MPa; EN 1998-3 A.4.4.3(2)")).status(CheckStatus::Info)])
}

/// 🪢️ Circular-column FRP lap-splice clamping estimate, equations A.37 and A.38.
pub fn frp_splice(q: &Inputs<'_>) -> Outcome {
    use crate::retrofit::FrpSpliceClamp;
    if q.t("frp_splice_basis")? != "confirmed" { return Err(Refusal::new("en1998.frp-splice.basis", &["frp_splice_basis"], "Confirm the circular column and the basis of the design values", "Die Kreisstütze und die Grundlage der Bemessungswerte bestätigen")); }
    let input = FrpSpliceClamp { diameter: q.n("frp_splice_diameter")?, bar_area: q.n("frp_splice_bar_area")?, bar_strength: q.n("frp_splice_strength")?, perimeter: q.n("frp_splice_perimeter")?, bar_count: q.n("frp_splice_count")?, bar_diameter: q.n("frp_splice_bar_diameter")?, cover: q.n("frp_splice_cover")?, splice_length: q.n("frp_splice_length")?, existing_pressure: q.n("frp_splice_existing")?, frp_modulus: q.n("frp_splice_modulus")? };
    let (pressure, thickness) = input.estimate().ok_or_else(|| q.refuse("en1998.frp-splice.values", &["frp_splice_diameter", "frp_splice_bar_area", "frp_splice_strength", "frp_splice_perimeter", "frp_splice_count", "frp_splice_bar_diameter", "frp_splice_length", "frp_splice_modulus"], &["frp_splice_cover", "frp_splice_existing"], "Enter valid values; the required clamping pressure must be above the existing one", "Gültige Werte angeben; der erforderliche Klemmdruck muss über dem vorhandenen liegen"))?;
    let jacket = format!("tf = {thickness:.6} mm; EN 1998-3 A.37");
    Ok(vec![
        Row::new("clamping-pressure", "Required lap-splice clamping pressure", "Erforderlicher Klemmdruck des Bewehrungsstoßes", QuantityKind::Pressure, pressure * 1e6, 0.0, format!("σl = {pressure:.6} MPa; EN 1998-3 A.38")).status(CheckStatus::Info),
        Row::new("jacket-thickness", "Estimated FRP jacket thickness", "Geschätzte Dicke der Faserverbundumschnürung", QuantityKind::Length, thickness / 1000.0, 0.0, format!("{jacket}; clamping estimate only"))
            .german(&format!("{jacket}; nur Schätzung der Klemmung")).status(CheckStatus::Info),
    ])
}

/// 🪢️ Rounded rectangular FRP lap-splice clamping and jacket thickness estimates.
pub fn rectangular_frp_splice(q: &Inputs<'_>) -> Outcome {
    use crate::retrofit::FrpSpliceClamp;
    if q.t("rect_splice_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.rectangular-splice.basis", &["rect_splice_basis"], "Confirm the geometry and the materials of the splice in the rounded rectangular section", "Die Geometrie und die Werkstoffe des Stoßes im gerundeten Rechteckquerschnitt bestätigen"));
    }
    let input = FrpSpliceClamp {
        diameter: q.n("rect_splice_width")?,
        bar_area: q.n("frp_splice_bar_area")?,
        bar_strength: q.n("frp_splice_strength")?,
        perimeter: q.n("frp_splice_perimeter")?,
        bar_count: q.n("frp_splice_count")?,
        bar_diameter: q.n("frp_splice_bar_diameter")?,
        cover: q.n("frp_splice_cover")?,
        splice_length: q.n("frp_splice_length")?,
        existing_pressure: q.n("frp_splice_existing")?,
        frp_modulus: q.n("frp_splice_modulus")?,
    };
    let (pressure, thickness) = input
        .estimate_rectangular(q.n("rect_splice_height")?, q.n("rect_splice_radius")?)
        .ok_or_else(|| q.refuse("en1998.rectangular-splice.values", &["rect_splice_width", "rect_splice_height", "rect_splice_radius", "frp_splice_bar_area", "frp_splice_strength", "frp_splice_perimeter", "frp_splice_count", "frp_splice_bar_diameter", "frp_splice_length", "frp_splice_modulus"], &["frp_splice_cover", "frp_splice_existing"], "Enter valid values; the required clamping pressure must be above the existing one", "Gültige Werte angeben; der erforderliche Klemmdruck muss über dem vorhandenen liegen"))?;
    let pressure_pa = pressure * 1e6;
    if !pressure_pa.is_finite() {
        return Err(Refusal::new("en1998.rectangular-splice.too-large", &["frp_splice_strength", "frp_splice_bar_area", "frp_splice_length"], "The clamping pressure is too large to be calculated; check these values", "Der Klemmdruck ist zu groß für die Berechnung; diese Werte prüfen"));
    }
    Ok(vec![
        Row::new("clamping-pressure", "Required lap-splice clamping pressure", "Erforderlicher Klemmdruck des Bewehrungsstoßes", QuantityKind::Pressure, pressure_pa, 0.0, format!("σl = {pressure:.6} MPa (EN 1998-3 A.38)")).status(CheckStatus::Info),
        Row {
            steps: LocalizedCopy::new(
                format!("tf = {thickness:.6} mm (EN 1998-3 A.4.4.4(2)). Unverified: the shape factor ks = 2R/D with the larger side D is not yet compared with the printed standard."),
                format!("tf = {} mm (EN 1998-3 A.4.4.4(2)). Ungeprüft: der Formbeiwert ks = 2R/D mit der größeren Seite D ist noch nicht mit der gedruckten Norm verglichen.", semio_s_plugin_norm_compliance::german_number(format_args!("{thickness:.6}"))),
            ),
            ..Row::new("jacket-thickness", "Estimated FRP jacket thickness", "Geschätzte Dicke der Faserverbundumschnürung", QuantityKind::Length, thickness / 1000.0, 0.0, String::new()).status(CheckStatus::UnverifiedBasis)
        },
    ])
}

fn frp_parameters(q: &Inputs<'_>, source: &str) -> Result<(f64, f64, f64, f64), Refusal> {
    let (basis, material) = (q.t("effective_frp_basis")?, q.t("effective_frp_material")?);
    if basis != "confirmed" {
        return Err(Refusal::new("en1998.effective-frp.basis", &["effective_frp_basis"], "Confirm the wrap, its geometry and its materials", "Die Umschnürung, ihre Geometrie und ihre Werkstoffe bestätigen"));
    }
    if source.trim().is_empty() {
        return Err(Refusal::missing("effective_frp_source"));
    }
    crate::retrofit::frp_effective::effective_frp(
        basis,
        source,
        material,
        q.n("effective_frp_width")?,
        q.n("effective_frp_height")?,
        q.n("effective_frp_radius")?,
        q.n("effective_frp_thickness")?,
        q.n("effective_frp_modulus")?,
        q.n("effective_frp_strength")?,
        q.n("effective_frp_concrete")?,
    ).ok_or_else(|| q.refuse("en1998.effective-frp.values", &["effective_frp_width", "effective_frp_height", "effective_frp_radius", "effective_frp_thickness", "effective_frp_modulus", "effective_frp_strength", "effective_frp_concrete"], &[], "Enter values above zero; the corner radius must fit into the section", "Werte über null angeben; der Eckradius muss in den Querschnitt passen"))
}

/// 🧵️ Corrected effective FRP stress and confinement parameter for a documented wrapped section.
pub fn effective_frp_parameters(q: &Inputs<'_>) -> Outcome {
    let source = q.t("effective_frp_source")?;
    let (_, _, stress, confinement) = frp_parameters(q, source)?;
    let stress_pa = stress * 1e6;
    if !stress_pa.is_finite() {
        return Err(Refusal::new("en1998.effective-frp.too-large", &["effective_frp_modulus", "effective_frp_strength", "effective_frp_thickness"], "The effective stress is too large to be calculated; check these values", "Die wirksame Spannung ist zu groß für die Berechnung; diese Werte prüfen"));
    }
    Ok(vec![
        Row::new("effective-stress", "Corrected effective FRP stress", "Korrigierte wirksame Faserverbundspannung", QuantityKind::Pressure, stress_pa, 0.0, format!("ff,e = {stress:.6} MPa (A.35)")).cited(source).status(CheckStatus::Info),
        Row::new("confinement-parameter", "FRP confinement parameter", "Faserverbund-Umschnürungsparameter", QuantityKind::Dimensionless, confinement, 0.0, format!("αρf ff,e/fc = {confinement:.6} (A.36)")).cited(source).status(CheckStatus::Info),
    ])
}


/// 🧱️ Verifies the covered chord rotation of a continuous-bar member end with a qualified wrap.
pub fn frp_chord_rotation(q: &Inputs<'_>) -> Outcome {
    let basis = q.t("frp_rotation_basis").unwrap_or("");
    let reference = q.t("frp_rotation_reference").unwrap_or("").trim();
    let evidence = |key, status, steps| Row::evidence(
        key, "FRP chord rotation basis", "Grundlage der Faserverbund-Sehnenrotation", status, steps,
    );
    let pending = || evidence("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
        "Document the continuous bars, wrap, corrected A.1 baseline, near-collapse demand and unwrapped moment envelope for the same end and direction.",
        "Durchlaufende Bewehrung, Umschnürung, korrigierten A.1-Ausgangswert, Einwirkung im Versagensgrenzzustand und Momentenhüllkurve im nicht umwickelten Bereich für dasselbe Ende und dieselbe Richtung dokumentieren.",
    ));
    if basis == "outside" {
        return Ok(vec![evidence("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "Use the project verification for this reinforcement and detailing basis.",
            "Projektbezogenen Nachweis für diese Bewehrungs- und Detailgrundlage verwenden.",
        ))]);
    }
    let qualify = || {
        if basis != "continuous" || reference.is_empty() {
            return None;
        }
        let source = q.t("effective_frp_source").ok()?;
        let (_, _, _, exponent) = frp_parameters(q, source).ok()?;
        let baseline = q.n("frp_rotation_baseline").ok()?;
        let demand = q.n("frp_rotation_demand").ok()?;
        let gamma = q.n("frp_rotation_gamma").ok()?;
        let outside = q.n("frp_rotation_outside").ok()?;
        if ![baseline, gamma].into_iter().all(|value| value.is_finite() && value > 0.0)
            || ![demand, outside].into_iter().all(|value| value.is_finite() && value >= 0.0)
        {
            return None;
        }
        Some((baseline, demand, gamma, outside, exponent))
    };
    let Some((baseline, demand, gamma, outside, exponent)) = qualify() else {
        return Ok(vec![pending()]);
    };
    let kind = QuantityKind::Dimensionless;
    const MIN_OVERSTRENGTH: f64 = 1.3;
    let factor = Row::new("overstrength", "End moment overstrength for the wrap check", "Überfestigkeit des Endmoments für den Umschnürungsnachweis",
        kind, MIN_OVERSTRENGTH, gamma, format!("γRd = {gamma:.4}, γRd,min = {MIN_OVERSTRENGTH:.1}")).cited(reference);
    if gamma < MIN_OVERSTRENGTH {
        return Ok(vec![factor, pending()]);
    }
    let wrap = Row::new("wrap-extent", "Yield utilisation outside the FRP wrap", "Fließausnutzung außerhalb der Faserverbundumschnürung",
        kind, outside, 1.0, format!("max |M|/My = {outside:.6} at γRd = {gamma:.4}")).german(&format!("max |M|/My = {} bei γRd = {}", semio_s_plugin_norm_compliance::german_number(format_args!("{outside:.6}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma:.4}")))).cited(reference);
    let capacity = baseline * 25.0_f64.powf(exponent);
    if outside > 1.0 || !capacity.is_finite() {
        return Ok(vec![factor, wrap, evidence("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Chord rotation is unverified when the unwrapped region yields or the computed capacity is outside the numerical range.",
            "Die Sehnendrehung bleibt ungeprüft, wenn der nicht umwickelte Bereich fließt oder die berechnete Kapazität außerhalb des Zahlenbereichs liegt.",
        ))]);
    }
    Ok(vec![factor, wrap, Row::new(
        "near-collapse", "Near-collapse chord rotation of the FRP-wrapped member end",
        "Sehnendrehung am umwickelten Bauteilende im Versagensgrenzzustand",
        kind, demand, capacity,
        format!("θEd = {demand:.8e} rad, θum = {baseline:.8e} × 25^{exponent:.8e} = {capacity:.8e} rad"),
    ).cited(reference)])
}

fn end_lap_parameters(q: &Inputs<'_>, source: &str) -> Result<(f64, f64), Refusal> {
    if source.trim().is_empty() {
        return Err(Refusal::missing("lap_rotation_source"));
    }
    if q.t("lap_rotation_basis")? != "confirmed" {
        return Err(Refusal::new("en1998.end-lap.basis", &["lap_rotation_basis"], "Confirm the basis of the end lap", "Die Grundlage des Endstoßes bestätigen"));
    }
    frp_end_lap::estimate(q.n("lap_rotation_length")?, q.n("lap_rotation_wrap")?, q.n("lap_rotation_bar")?, q.n("lap_rotation_yield")?, q.n("lap_rotation_concrete")?, q.n("lap_rotation_confinement")?, q.n("lap_rotation_bars")?)
        .ok_or_else(|| {
            let (bars, wrap) = (frp_end_lap::BARS_MIN, frp_end_lap::WRAP_PER_LAP);
            q.refuse("en1998.end-lap.values", &["lap_rotation_length", "lap_rotation_wrap", "lap_rotation_bar", "lap_rotation_yield", "lap_rotation_concrete", "lap_rotation_bars"], &["lap_rotation_confinement"],
                &format!("Enter values above zero, a whole number of at least {bars} bars and a wrap of at least {wrap} times the lap length"),
                &format!("Werte über null, eine ganze Stabzahl von mindestens {bars} und eine Umschnürung von mindestens dem {}-Fachen der Stoßlänge angeben", wrap.to_string().replace('.', ",")))
        })
}

/// 🧵️ Reports the end-lap plastic-rotation factor without claiming retrofit compliance.
pub fn end_lap_rotation(q: &Inputs<'_>) -> Outcome {
    let source = q.t("lap_rotation_source")?;
    let (minimum, reduction) = end_lap_parameters(q, source)?;
    Ok(vec![
        Row::new("minimum-lap", "Estimated minimum lap length", "Geschätzte Mindeststoßlänge", QuantityKind::Length, minimum / 1000.0, 0.0, format!("l₀u,min = {minimum:.3} mm")).cited(source).status(CheckStatus::Info),
        Row::new("plastic-factor", "Plastic-rotation factor only", "Nur Faktor des plastischen Drehanteils", QuantityKind::Dimensionless, reduction, 0.0, format!("min(1, l₀/l₀u,min) = {reduction:.6}")).cited(source).status(CheckStatus::Info),
    ])
}


/// 🧮️ Verifies total chord rotation with a separately evaluated yield component and a reduced plastic component.
pub fn end_lap_total_rotation(q: &Inputs<'_>) -> Outcome {
    let basis = q.t("lap_total_basis").unwrap_or("");
    let reference = q.t("lap_total_reference").unwrap_or("").trim();
    let evidence = |key, status, steps| Row::evidence(
        key, "FRP end-lap chord rotation basis", "Grundlage der Faserverbund-Endstoßrotation", status, steps,
    );
    if basis == "outside" {
        return Ok(vec![evidence("outside", CheckStatus::NotApplicable, LocalizedCopy::new(
            "Use the project verification for the applicable lap and reinforcement type.",
            "Projektbezogenen Nachweis für den anwendbaren Stoß- und Bewehrungstyp verwenden.",
        ))]);
    }
    let qualify = || {
        if basis != "documented" || reference.is_empty() {
            return None;
        }
        let source = q.t("lap_rotation_source").ok()?;
        let (minimum, reduction) = end_lap_parameters(q, source).ok()?;
        let yield_rotation = q.n("lap_total_yield").ok()?;
        let plastic_rotation = q.n("lap_total_plastic").ok()?;
        let demand = q.n("lap_total_demand").ok()?;
        if !yield_rotation.is_finite() || yield_rotation <= 0.0
            || ![plastic_rotation, demand].into_iter().all(|value| value.is_finite() && value >= 0.0)
        {
            return None;
        }
        let capacity = yield_rotation + reduction * plastic_rotation;
        capacity.is_finite().then_some((minimum, reduction, yield_rotation, plastic_rotation, demand, capacity))
    };
    let Some((minimum, reduction, yield_rotation, plastic_rotation, demand, capacity)) = qualify() else {
        return Ok(vec![evidence("unconfirmed", CheckStatus::UnverifiedBasis, LocalizedCopy::new(
            "Document the straight ribbed end lap, wrap coverage, lap-adjusted yield rotation and A.3 plastic capacity using doubled compression reinforcement and transverse steel confinement for the same end.",
            "Geraden gerippten Endstoß, Umschnürungslänge, stoßbereinigte Fließdrehung und plastische Drehkapazität nach A.3 mit doppelter Druckbewehrung und Umschnürung durch Querbewehrung für dasselbe Ende dokumentieren.",
        ))]);
    };
    Ok(vec![Row::new("near-collapse", "Near-collapse chord rotation at the FRP-wrapped end lap",
        "Sehnendrehung im Versagensgrenzzustand am umwickelten Endstoß", QuantityKind::Dimensionless,
        demand, capacity, format!("l₀u,min = {minimum:.6} mm, θEd = {demand:.8e} rad, θum = {yield_rotation:.8e} + {reduction:.8e} × {plastic_rotation:.8e} = {capacity:.8e} rad"),
    ).cited(reference)])
}
