//! 🧱️ EN 1991-1-1 catalogue entries E11.01 … E11.09: densities, partitions, imposed loads and reductions, barriers, forklifts, load spreading and wheel pressures.

use super::*;

fn material_gamma(c: &Case, suffix: &str) -> Result<(String, f64), Refusal> {
    let name = c.s(&format!("material{suffix}"))?.to_string();
    let entered = format!("gamma{suffix}");
    let gamma = if c.opt(&entered).is_some() {
        c.pos(&entered)?
    } else {
        part_1_1::self_weight_n_m3(&name, c.annex).ok_or_else(|| {
            Refusal::new("en1991.density.no-value", &[format!("material{suffix}").as_str(), entered.as_str()], "The table of the chosen annex has no unit weight for “{value}”; choose another material or enter the unit weight", "Die Tabelle des gewählten Anhangs hat keine Wichte für „{value}“; einen anderen Werkstoff wählen oder die Wichte eingeben").with_value(&name)
        })?
    };
    Ok((name, gamma))
}

fn e11_01(c: &Case) -> R {
    let mut out = Vec::new();
    let mut total = 0.0;
    for suffix in ["", "2", "3"] {
        if suffix != "" && ![format!("gamma{suffix}"), format!("thickness{suffix}")].iter().any(|key| c.num.contains_key(key)) && !c.text.contains_key(&format!("material{suffix}")) { continue; }
        let (name, gamma) = material_gamma(c, suffix)?;
        let t = c.pos(&format!("thickness{suffix}"))?;
        let g = gamma * t;
        total += g;
        out.push(Outcome::info(&format!("g{suffix}"), &format!("Layer {}", case_word("material", &name, false)), &format!("Schicht {}", case_word("material", &name, true)), QuantityKind::Pressure, g).steps(format!("g = γ·t = {:.2} kN/m³ · {:.3} m = {:.3} kN/m².", gamma / 1000.0, t, g / 1000.0)).basis(&["ndp.en1991.e11.density"]));
    }
    out.push(Outcome::info("total", "Sum of layers g_k", "Summe der Schichten g_k", QuantityKind::Pressure, total).steps(format!("g_k = Σ γ·t = {:.3} kN/m².", total / 1000.0)).basis(&["ndp.en1991.e11.density"]));
    Ok(out)
}

fn e11_02(c: &Case) -> R {
    let (line, sources) = match c.opt("wall_load") {
        Some(v) => (v, &["wall_load"][..]),
        None => (c.pos("wall_gamma")? * c.pos("wall_thickness")? * c.pos("wall_height")? + c.n("finish")?, &["wall_gamma", "wall_thickness", "wall_height", "finish"][..]),
    };
    let q = part_1_1::partition_allowance_pa(line / 1000.0, c.annex).ok_or_else(|| {
        let (load, limit) = (format!("{:.2}", line / 1000.0), semio_s_plugin_norm_compliance::ndp_number(&format!("ndp.en1991.partition.band{}.limit", part_1_1::partition_bands(c.annex)), c.annex));
        Refusal::new("en1991.partition.too-heavy", sources, format!("The wall weighs {load} kN/m; only up to {limit} kN/m may it count as an area load, so enter it as a line load of its own"), format!("Die Wand wiegt {} kN/m; nur bis {} kN/m darf sie als Flächenlast angesetzt werden, deshalb als eigene Linienlast eingeben", german_number(&load), german_number(limit)))
    })?;
    Ok(vec![
        Outcome::info("line", "Wall line load g", "Wandlast g", QuantityKind::Force, line).steps(format!("g = {:.3} kN/m.", line / 1000.0)).basis(&["ndp.en1991.e11.partition"]),
        Outcome::info("delta_q", "Equivalent uniform load Δq_k", "Ersatzflächenlast Δq_k", QuantityKind::Pressure, q).steps(format!("Δq_k = {:.2} kN/m² for g = {:.3} kN/m.", q / 1000.0, line / 1000.0)).steps_de(format!("Δq_k = {} kN/m² für g = {} kN/m.", german_number(format_args!("{:.2}", q / 1000.0)), german_number(format_args!("{:.3}", line / 1000.0)))).basis(&["ndp.en1991.e11.partition"]),
    ])
}

fn category_row(c: &Case) -> Result<(String, f64, f64), Refusal> {
    let cat = c.s("category")?.to_string();
    let (q, big_q) = part_1_1::imposed_row(&cat, c.annex).ok_or_else(|| {
        let known = part_1_1::categories(c.annex).join(", ");
        Refusal::new("en1991.imposed.no-row", &["category"], format!("The load table of the chosen annex has no category {{value}}; it has {known}"), format!("Die Lasttabelle des gewählten Anhangs hat keine Kategorie {{value}}; sie hat {known}")).with_value(&cat)
    })?;
    Ok((cat, q * 1000.0, big_q * 1000.0))
}

/// 🏷️ The entered use category; one that neither annex knows is refused.
fn known_category(c: &Case) -> Result<String, Refusal> {
    let category = c.s("category")?.trim().to_ascii_uppercase();
    if part_1_1::is_category(&category) { Ok(category) } else { Err(Refusal::not_offered("category", category)) }
}

fn e11_03(c: &Case) -> R {
    let (cat, q, big_q) = category_row(c)?;
    let (area, small) = (part_1_1::LIGHT_VEHICLE_AREA_M2, part_1_1::LIGHT_VEHICLE_SMALL_AREA_KN_M2);
    let (area_en, area_de) = if c.de() && cat.eq_ignore_ascii_case("F") { (format!(" On a loaded area of at most {area:.0} m² it is {small:.2} kN/m²."), format!(" Bei einer belasteten Fläche bis {area:.0} m² sind es {} kN/m².", german_number(format_args!("{small:.2}")))) } else { Default::default() };
    let mut out = vec![
        Outcome::info("q_k", "Uniformly distributed load q_k", "Gleichmäßig verteilte Last q_k", QuantityKind::Pressure, q).steps(format!("Category {cat}: q_k = {:.2} kN/m².{area_en}", q / 1000.0)).steps_de(format!("Kategorie {cat}: q_k = {} kN/m².{area_de}", german_number(format_args!("{:.2}", q / 1000.0)))).basis(&["ndp.en1991.e11.na-table"]),
        Outcome::info("Q_k", "Concentrated load Q_k", "Einzellast Q_k", QuantityKind::Force, big_q).steps(format!("Category {cat}: Q_k = {:.2} kN on 50 × 50 mm.", big_q / 1000.0)).steps_de(format!("Kategorie {cat}: Q_k = {} kN auf 50 × 50 mm.", german_number(format_args!("{:.2}", big_q / 1000.0)))).basis(&["ndp.en1991.e11.na-table"]),
    ];
    if let Some(depth) = c.opt("depth") {
        out.push(Outcome::info("line", "Line load over the depth", "Linienlast über die Tiefe", QuantityKind::Force, q * depth).steps(format!("q_k·depth = {:.2} kN/m² · {depth:.2} m = {:.2} kN/m.", q / 1000.0, q * depth / 1000.0)).steps_de(format!("q_k·Tiefe = {} kN/m² · {} m = {} kN/m.", german_number(format_args!("{:.2}", q / 1000.0)), german_number(format_args!("{depth:.2}")), german_number(format_args!("{:.2}", q * depth / 1000.0)))).basis(&["ndp.en1991.e11.na-table"]));
    }
    Ok(out)
}

fn e11_04(c: &Case) -> R {
    let cat = known_category(c)?;
    let area = c.pos("area")?;
    let n = c.whole("storeys")?;
    c.within("storeys", 1.0..=f64::from(u8::MAX))?;
    let a = part_1_1::alpha_a(&cat, area, c.annex);
    let an = part_1_1::alpha_n(&cat, n, c.annex);
    let (area_clause, storey_clause) = if c.de() { ("6.1a/b DE", "6.2 DE") } else { ("6.1", "6.2") };
    Ok(vec![
        Outcome::info("alpha_a", "Area reduction α_A for a secondary member", "Flächenabminderung α_A für ein sekundäres Tragglied", QuantityKind::Dimensionless, a).steps(format!("({area_clause}) · {cat} · A = {area:.1} m² · α_A = {a:.4}.")).steps_de(format!("({area_clause}) · {cat} · A = {} m² · α_A = {}.", german_number(format_args!("{area:.1}")), german_number(format_args!("{a:.4}")))),
        Outcome::info("alpha_n", "Storey reduction α_n for a vertical member", "Geschossabminderung α_n für ein vertikales Tragglied", QuantityKind::Dimensionless, an).steps(format!("({storey_clause}) · {cat} · n = {n} · α_n = {an:.4}.")).steps_de(format!("({storey_clause}) · {cat} · n = {n} · α_n = {}.", german_number(format_args!("{an:.4}")))),
    ])
}

fn e11_05(c: &Case) -> R {
    let cat = known_category(c)?;
    let line = match (c.annex, cat.chars().next()) {
        (AnnexChoice::De, Some('A' | 'H' | 'F')) => 0.5,
        (AnnexChoice::De, Some('B' | 'T')) if matches!(cat.as_str(), "B1" | "T1") => 0.5,
        (AnnexChoice::De, Some('C')) if matches!(cat.as_str(), "C5" | "C6") => 2.0,
        (AnnexChoice::De, Some('B' | 'C' | 'D' | 'E' | 'T')) => 1.0,
        (_, Some('A' | 'B')) => 0.5,
        (_, Some('C')) if cat == "C5" => 3.0,
        (_, Some('C')) if cat == "C1" => 0.5,
        (_, Some('C' | 'D')) => 1.0,
        (_, Some('E')) => 2.0,
        _ => return Err(Refusal::new("en1991.barrier.no-load", &["category"], "The table of the chosen annex has no barrier load for category {value} of its own; category Z takes the one of the building part it belongs to", "Die Tabelle des gewählten Anhangs hat für die Kategorie {value} keine eigene Geländerlast; für Kategorie Z gilt die des zugehörigen Gebäudeteils").with_value(&cat)),
    };
    let mut out = vec![Outcome::info("q_k", "Barrier line load q_k at 1.2 m", "Geländerlast q_k in 1,2 m Höhe", QuantityKind::Force, line * 1000.0).steps(format!("Category {cat}: q_k = {line:.1} kN/m.")).steps_de(format!("Kategorie {cat}: q_k = {} kN/m.", german_number(format_args!("{:.1}", line)))).basis(&["ndp.en1991.e11.barrier"])];
    if let Some([m, v, _, _]) = c.together(["mass", "speed", "delta_c", "delta_b"])? {
        let travel = c.pos("delta_c")? + c.pos("delta_b")?;
        let f = 0.5 * m * v * v / travel;
        out.push(Outcome::info("F_k", "Vehicle barrier force F = ½mv²/(δ_c+δ_b)", "Anpralllast Rückhaltesystem F = ½mv²/(δ_c+δ_b)", QuantityKind::Force, f).steps(format!("F = ½·{m:.0}·{v:.2}²/{travel:.3} = {:.1} kN.", f / 1000.0)).basis(&["ndp.en1991.e11.barrier"]));
    }
    Ok(out)
}

fn e11_06(c: &Case) -> R {
    let annex = c.annex;
    let (q, big_q) = part_1_1::imposed_row("H", annex).ok_or_else(|| Refusal::new("en1991.imposed.no-category-h", &[], "The table of imposed loads has no row for category H", "Die Tabelle der Nutzlasten hat keine Zeile für die Kategorie H"))?;
    Ok(vec![
        Outcome::info("q_k", "Roof category H uniform load", "Dach Kategorie H Flächenlast", QuantityKind::Pressure, q * 1000.0).steps(format!("q_k = {q:.2} kN/m² (not combined with snow when zero).")).steps_de(format!("q_k = {} kN/m² (nicht mit Schnee kombiniert, wenn null).", german_number(format_args!("{q:.2}")))).basis(&["ndp.en1991.e11.na-table"]),
        Outcome::info("Q_k", "Roof category H concentrated load", "Dach Kategorie H Einzellast", QuantityKind::Force, big_q * 1000.0).steps(format!("Q_k = {big_q:.2} kN on 50 × 50 mm.")).steps_de(format!("Q_k = {} kN auf 50 × 50 mm.", german_number(format_args!("{:.2}", big_q)))).basis(&["ndp.en1991.e11.na-table"]),
    ])
}

fn e11_07(c: &Case) -> R {
    let class = c.whole("class")?;
    let axle = match class { 1 => 26.0, 2 => 40.0, 3 => 63.0, 4 => 90.0, 5 => 140.0, 6 => 170.0, _ => return Err(Refusal::not_offered("class", class)) };
    let phi = match c.s("tyres")? { "pneumatic" => 1.4, "solid" => 2.0, other => return Err(Refusal::not_offered("tyres", other)) };
    let q = phi * axle * 1000.0;
    Ok(vec![Outcome::info("axle", "Dynamic axle load φ Q_k", "Dynamische Achslast φ Q_k", QuantityKind::Force, q).steps(format!("FL{class}: φ = {phi}, axle load Q_k = {axle} kN (Table 6.6) → {:.1} kN.", q / 1000.0)).steps_de(format!("FL{class}: φ = {}, Achslast Q_k = {} kN (Tabelle 6.6) → {} kN.", german_number(phi), german_number(axle), german_number(format_args!("{:.1}", q / 1000.0)))).basis(&["ndp.en1991.e11.forklift"])])
}

fn e11_08(c: &Case) -> R {
    let (a, b) = (c.pos("a")?, c.pos("b")?);
    let cover = c.n("cover")?;
    let slab_half = c.n("slab_thickness")? / 2.0;
    let (sa, sb) = (a + 2.0 * (cover + slab_half), b + 2.0 * (cover + slab_half));
    let p = c.pos("load")? / (sa * sb);
    Ok(vec![
        Outcome::info("footprint", "Spread footprint area at mid-plane", "Ausbreitungsfläche in Plattenmitte", QuantityKind::Area, sa * sb).steps(format!("{a:.3}×{b:.3} m spread at 45° through {:.3} m → {sa:.3}×{sb:.3} m.", cover + slab_half)).steps_de(format!("{}×{} m Ausbreitung unter 45° über {} m → {}×{} m.", german_number(format_args!("{a:.3}")), german_number(format_args!("{b:.3}")), german_number(format_args!("{:.3}", cover + slab_half)), german_number(format_args!("{sa:.3}")), german_number(format_args!("{sb:.3}")))),
        Outcome::info("pressure", "Spread pressure", "Pressung nach Ausbreitung", QuantityKind::Pressure, p).steps(format!("p = Q/(a'·b') = {:.2} kN/m².", p / 1000.0)),
    ])
}

fn e11_09(c: &Case) -> R {
    let (q, a, b) = (c.pos("load")?, c.pos("a")?, c.pos("b")?);
    let p = q / (a * b);
    Ok(vec![Outcome::info("pressure", "Wheel contact pressure", "Radaufstandspressung", QuantityKind::Pressure, p).steps(format!("p = {:.1} kN / ({a:.3}·{b:.3} m²) = {:.1} kN/m².", q / 1000.0, p / 1000.0))])
}

pub(super) const ENTRIES: &[Entry] = &[
    Entry { id: "E11.01", standard: "EN 1991-1-1", clause: "Annex A", en: "Self-weight of construction layers", de: "Eigenlast von Bauteilschichten", inputs: &["material", "thickness", "gamma", "material2", "gamma2", "thickness2", "material3", "gamma3", "thickness3"], eval: e11_01 },
    Entry { id: "E11.02", standard: "EN 1991-1-1", clause: "5.2", en: "Movable partitions and façades", de: "Bewegliche Trennwände und Fassaden", inputs: &["wall_load", "wall_gamma", "wall_thickness", "wall_height", "finish"], eval: e11_02 },
    Entry { id: "E11.03", standard: "EN 1991-1-1", clause: "6.3.1.2", en: "Imposed loads on buildings by category", de: "Nutzlasten Gebäude nach Kategorie", inputs: &["category", "depth"], eval: e11_03 },
    Entry { id: "E11.04", standard: "EN 1991-1-1", clause: "6.3.1.2", en: "Reduction factors α_A and α_n", de: "Abminderungsbeiwerte α_A und α_n", inputs: &["category", "area", "storeys"], eval: e11_04 },
    Entry { id: "E11.05", standard: "EN 1991-1-1", clause: "6.4", en: "Horizontal loads on barriers", de: "Horizontallasten auf Absturzsicherungen", inputs: &["category", "mass", "speed", "delta_c", "delta_b"], eval: e11_05 },
    Entry { id: "E11.06", standard: "EN 1991-1-1", clause: "6.3.4", en: "Roofs category H", de: "Dächer Kategorie H", inputs: &[], eval: e11_06 },
    Entry { id: "E11.07", standard: "EN 1991-1-1", clause: "6.3.3", en: "Forklift trucks", de: "Gabelstapler", inputs: &["class", "tyres"], eval: e11_07 },
    Entry { id: "E11.08", standard: "EN 1991-1-1", clause: "6.3.1", en: "Load spreading through layers", de: "Lastausbreitung durch Schichten", inputs: &["load", "a", "b", "cover", "slab_thickness"], eval: e11_08 },
    Entry { id: "E11.09", standard: "EN 1991-1-1", clause: "6.3.3", en: "Wheel contact pressure", de: "Radaufstandspressung", inputs: &["load", "a", "b"], eval: e11_09 },
];
