"""Applies the compliance-gate fixes to a source tree: python3 -I gate-fix.py <root> [group …]. Each edit must match exactly once; applied edits are skipped."""
import sys, os

N = "✏️s/🔌️plugins/📕️norm/🗿️artifacts"
S = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"

def edit(path, old, new):
    text = open(path, encoding="utf-8").read()
    if new in text:
        return
    assert text.count(old) == 1, (path, old[:80], text.count(old))
    open(path, "w", encoding="utf-8").write(text.replace(old, new))

def en1996(root):
    base = f"{root}/{N}/🪨️en1996/{S}"
    walls = f"{base}/⚖️masonry/🧱️evaluate-wall/🏋️load-case-checks/🦀️.rs"
    edit(walls, '''        be = if bottom > top {
            be.remedy(Remedy::at_most(wall_subject(wall, &wall_path(wall, "eccentricityBottomM")), Quantity::length_m(bottom), Quantity::length_m(e_lim), loc("Reduce bottom eccentricity.", "Exzentrizität unten reduzieren.")))
        } else if top > bottom {
            be.remedy(Remedy::at_most(wall_subject(wall, &wall_path(wall, "eccentricityTopM")), Quantity::length_m(top), Quantity::length_m(e_lim), loc("Reduce top eccentricity.", "Exzentrizität oben reduzieren.")))
        } else {
            be.remedy(Remedy::advisory(wall_subject(wall, &wall_path(wall, "eccentricityBottomM")), loc(&format!("Reduce the top and the bottom eccentricity to at most {e_lim:.4} m."), &format!("Die obere und die untere Exzentrizität auf höchstens {} m reduzieren.", semio_s_plugin_norm_compliance::german_number(format_args!("{e_lim:.4}"))))))
        };
''', '''        let over: Vec<_> = [("eccentricityTopM", top, "Reduce top eccentricity.", "Exzentrizität oben reduzieren."), ("eccentricityBottomM", bottom, "Reduce bottom eccentricity.", "Exzentrizität unten reduzieren.")].into_iter().filter(|(_, e, _, _)| *e > e_lim).collect();
        let joint: Vec<String> = if over.len() > 1 { over.iter().map(|(field, ..)| wall_path(wall, field)).collect() } else { Vec::new() };
        for (field, e, en, de) in over {
            let mut remedy = Remedy::at_most(wall_subject(wall, &wall_path(wall, field)), Quantity::length_m(e), Quantity::length_m(e_lim), loc(en, de));
            remedy.options = joint.clone();
            be = be.remedy(remedy);
        }
''')
    vertical = f"{base}/📇️masonry-catalogue/🧱️vertical-load/🦀️.rs"
    edit(vertical, '''format!("W=ρ g t l²/4={load:.0} N, M=W l/6={:.0} N·m", load * w / 6.0)).basis''',
         '''format!("45° load triangle: W=ρ g t l²/4={load:.0} N, M=W l/6={:.0} N·m", load * w / 6.0)).steps_de(format!("45°-Lastdreieck: W=ρ g t l²/4={load:.0} N, M=W l/6={:.0} N·m", load * w / 6.0)).basis''')
    fire = f"{base}/📇️masonry-catalogue/🌦️serviceability-simplified-and-fire/🦀️.rs"
    for key, en, de, value in [("q-min", "lower q range", "untere q-Grenze", "lo"), ("q-max", "upper q range", "obere q-Grenze", "hi")]:
        edit(fire, f'''Outcome::info(QuantityKind::Dimensionless, "{key}", "{en}", "{de}", {value}, format!("q ∈ [{{lo}}, {{hi}}]")).basis(&rows),''',
             f'''Outcome::info(QuantityKind::Dimensionless, "{key}", "{en}", "{de}", {value}, format!("range of the system: q ∈ [{{lo}}, {{hi}}]")).steps_de(format!("Spanne des Systems: q ∈ [{{}}; {{}}]", semio_s_plugin_norm_compliance::german_number(lo), semio_s_plugin_norm_compliance::german_number(hi))).basis(&rows),''')

def en1999(root):
    checks = f"{root}/{N}/🪶️en1999/{S}/💡️inferences/⚖️checks"
    members = f"{checks}/🧱️member-checks/🦀️.rs"
    edit(members, "fn jointly(mut remedies: Vec<Remedy>)", "pub fn jointly(mut remedies: Vec<Remedy>)")
    edit(members, "fn load_factor(holds: impl Fn(f64) -> bool)", "pub fn load_factor(holds: impl Fn(f64) -> bool)")
    edit(members, '''    let rem = run.loads(u_int, "Reduce the combined compression and bending demand", "Druck und Biegung gemeinsam senken", &[("nK", n.min(0.0)), ("mYK", my), ("mZK", mz)]);
''', '''    let at = |f: f64, ratio_n: f64, m_y_rd: f64| ratio(nc * f, ratio_n).powf(eta_c) + ratio(my * f, m_y_rd).powf(gamma_c) + ratio(mz * f, m_v_z).powf(xi_c);
    let factor = load_factor(|f| at(f, n_b_y, omega_lt * m_free_y).max(at(f, n_b_z, m_b_rd)) <= 1.0);
    let rem = if u_int > 1.0 { jointly(run.loads(1.0 / factor.max(1e-6), "Reduce the combined compression and bending demand", "Druck und Biegung gemeinsam senken", &[("nK", n.min(0.0)), ("mYK", my), ("mZK", mz)])) } else { Vec::new() };
''')
    outline = f"{checks}/🌀️free-outline-stability/🦀️.rs"
    edit(outline, '''    let rem = leaf_remedies("members", &member.id, &member.actions, u, &label, "Reduce the combined compression and bending demand", "Druck und Biegung gemeinsam senken", &[("nK", gov.n_ed.min(0.0)), ("mYK", gov.m_y_ed), ("mZK", gov.m_z_ed)]);
''', '''    let at = |f: f64, n_rd: f64, m_y_rd: f64| ratio(nc * f, n_rd).powf(eta_c) + ratio(gov.m_y_ed * f, m_y_rd).powf(gamma_c) + ratio(gov.m_z_ed * f, r.m_rd_z).powf(xi_c);
    let factor = load_factor(|f| at(f, n_y, r.omega_lt * r.m_rd_y).max(at(f, n_z, r.m_b_rd)) <= 1.0);
    let rem = if u > 1.0 { jointly(leaf_remedies("members", &member.id, &member.actions, 1.0 / factor.max(1e-6), &label, "Reduce the combined compression and bending demand", "Druck und Biegung gemeinsam senken", &[("nK", gov.n_ed.min(0.0)), ("mYK", gov.m_y_ed), ("mZK", gov.m_z_ed)])) } else { Vec::new() };
''')
    parts = f"{checks}/📏️parts/🦀️.rs"
    edit(parts, '''                    if c.verdict_cmp(&out[i]).is_gt() { out[i] = c; }
''', '''                    if c.verdict_cmp(&out[i]).is_gt() {
                        let other = std::mem::replace(&mut out[i], c);
                        tighten(&mut out[i], &other);
                    } else {
                        tighten(&mut out[i], &c);
                    }
''')
    text = open(parts, encoding="utf-8").read()
    if "fn tighten(" not in text:
        at = text.index("pub fn worst_by_id(")
        at = text.rfind("\n\n", 0, at) + 2
        helper = '''/// 🗜️ Keeps the load and fire reductions of a failing combination that is not the governing one: every at-most value of the kept check falls to the smallest any failing combination asks for, so applying them clears all combinations.
fn tighten(kept: &mut CheckResult, other: &CheckResult) {
    use semio_s_plugin_norm_compliance::{CheckStatus, Remedy, RemedyBound};
    if kept.status != CheckStatus::Fail || other.status != CheckStatus::Fail { return; }
    let reduces = |r: &Remedy| r.applicable && r.bound == RemedyBound::AtMost && (r.target.path.contains(".actions[id=") || r.target.path.starts_with("fireScenarios["));
    for remedy in other.remedies.iter().filter(|r| reduces(r)) {
        match kept.remedies.iter_mut().find(|k| reduces(k) && k.target.path == remedy.target.path && k.options.is_empty() == remedy.options.is_empty()) {
            Some(k) => if remedy.required.value.abs() < k.required.value.abs() { k.required = remedy.required.clone(); },
            None => kept.remedies.push(remedy.clone()),
        }
    }
    let mut joint: Vec<String> = Vec::new();
    for r in kept.remedies.iter().filter(|r| reduces(r) && !r.options.is_empty()) {
        if !joint.contains(&r.target.path) { joint.push(r.target.path.clone()); }
    }
    for r in kept.remedies.iter_mut().filter(|r| reduces(r) && !r.options.is_empty()) { r.options = joint.clone(); }
}

'''
        open(parts, "w", encoding="utf-8").write(text[:at] + helper + text[at:])
    fire = f"{checks}/🔥️fire-fatigue-checks/🦀️.rs"
    edit(fire, '''        rem
    };
    let (mut note_en, mut note_de) = member_gaps(member, section);''', '''        rem
    };
    let utilisations = |theta_0: f64, duration: f64| {
        semio_s_plugin_norm_compliance::record_ndp_reads(|| {
            let theta = part_1_2::member_temperature_c(theta_0, a_m_v, duration, cover.as_ref());
            let field = cover.is_none().then(|| part_1_2::temperature_field(section, alloy.f_o_pa, alloy.buckling_class_a, theta_0, duration, theta)).flatten();
            let r = fire_resistance(section, member, &alloy, &params, theta, field.as_ref());
            let buckling = if nc > 0.0 { (fire_ratio(nc, r.n_b) + fire_ratio(my, r.m_b) + fire_ratio(mz, r.m_z)).min(FIRE_UTILISATION_CEILING) } else { 0.0 };
            [cross_section(gov, &r), buckling, fire_ratio(my, r.m_b)]
        }).0
    };
    let joint_remedies = |row: usize, reads: &[(&str, f64)]| -> Vec<Remedy> {
        if theta_calc > target && utilisations(fire.theta_a, t_target)[row] <= 1.0 { return Vec::new(); }
        let theta_0 = if fire.theta_a > target { AMBIENT_C } else { fire.theta_a };
        let (mut lo, mut hi) = (0.0, fire.duration_s.max(0.0));
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if part_1_2::member_temperature_c(theta_0, a_m_v, mid, cover.as_ref()) <= target { lo = mid; } else { hi = mid; }
        }
        let u = utilisations(theta_0, lo)[row];
        if lo <= 0.0 || u >= FIRE_UTILISATION_CEILING { return Vec::new(); }
        let subject = |path: &str| SubjectRef::new(&fire.id, format!("fireScenarios[id={}].{path}", fire.id), loc("Fire scenario", "Brandszenario"));
        let mut rem = Vec::new();
        if theta_0 < fire.theta_a {
            rem.push(Remedy::at_most(subject("thetaA"), q_temp(fire.theta_a), q_temp(theta_0), loc("Start from the ambient member temperature.", "Von der Umgebungstemperatur des Bauteils ausgehen.")));
        }
        if lo < fire.duration_s {
            rem.push(Remedy::at_most(subject("durationS"), q_time(fire.duration_s), q_time(lo), loc("Shorten the fire duration and reduce the fire-situation loads together.", "Branddauer verkürzen und die Lasten der Brandsituation gemeinsam senken.")));
        }
        rem.extend(leaf_remedies("members", &member.id, &carried, u, &member_label(&member.id), "Reduce the fire-situation load together with the temperature", "Last der Brandsituation zusammen mit der Temperatur senken", reads));
        jointly(rem)
    };
    let (mut note_en, mut note_de) = member_gaps(member, section);''')
    edit(fire, '''[temperature_remedies(u, reads), assumed.remedies(member, u)].concat()''',
         '''[temperature_remedies(u, reads), if u > 1.0 { joint_remedies(row, reads) } else { Vec::new() }, assumed.remedies(member, u)].concat()''')
    edit(fire, "const FIRE_UTILISATION_CEILING: f64 = 1.0e6;", '''const FIRE_UTILISATION_CEILING: f64 = 1.0e6;

/// 🌡️ Ambient member temperature [°C] a fire scenario starts from when its entered start temperature already exceeds the target.
const AMBIENT_C: f64 = 20.0;''')

def en1992(root):
    path = f"{root}/{N}/🏛️en1992/{S}/💡️inferences/⚖️checks/📋️members/🔥️fire-anchorage-bridge-and-liquid-checks/🦀️.rs"
    text = open(path, encoding="utf-8").read()
    if "let bars_at =" in text:
        return
    start = text.index("        if let Some(distance) = placed.filter(|distance| *distance < a_req) {")
    end = text.index("        out.push(under_assumption(doc, member, ndps(fa, &[\"ndp.en1992.r-01.1\"")
    new = '''        let ample = part_1_2_fire::ample_width_m(member.support, fire.rating);
        let bars_at = |cover: f64| {
            let moved = RcMember { cover, ..member.clone() };
            let trial = Sec { bars: member_section(&moved, sec.c.fck * 1.0e6, 500.0e6, 200.0e9, annex, false).bars, ..sec.clone() };
            placed_axis_distance(&trial, member.kind, ample)
        };
        if a < a_req {
            let mut short = Vec::new();
            if fire.axis_distance < a_req {
                short.push(Remedy::at_least(
                    member_ref(doc, member, &member_path(&member.id, "fire.axisDistance")),
                    length_m(fire.axis_distance),
                    length_m(a_req),
                    l(
                        &format!("Increase fire axis distance of {} from {:.0} mm to at least {:.0} mm.", member.id, fire.axis_distance * 1000.0, a_req * 1000.0),
                        &format!("Achsabstand Brandschutz von {} von {:.0} mm auf mindestens {:.0} mm erhöhen.", member.id, fire.axis_distance * 1000.0, a_req * 1000.0),
                    ),
                ));
            }
            if let Some(distance) = placed_axis_distance(sec, member.kind, ample).filter(|distance| *distance < a_req - 1e-9) {
                match (1..=200u32).map(|step| member.cover + f64::from(step) * 0.001).find(|cover| bars_at(*cover).is_some_and(|reached| reached >= a_req - 1e-9)) {
                    Some(cover) => short.push(Remedy::at_least(
                        member_ref(doc, member, &member_path(&member.id, "cover")),
                        length_m(member.cover),
                        length_m(cover),
                        l(
                            &format!("Increase cover of {} from {:.0} mm to at least {:.0} mm so that the placed bars reach an axis distance of {:.0} mm.", member.id, member.cover * 1000.0, cover * 1000.0, a_req * 1000.0),
                            &format!("Betondeckung von {} von {:.0} mm auf mindestens {:.0} mm erhöhen, damit die angeordneten Stäbe einen Achsabstand von {:.0} mm erreichen.", member.id, member.cover * 1000.0, cover * 1000.0, a_req * 1000.0),
                        ),
                    )),
                    None => short.push(Remedy::advisory(
                        member_ref(doc, member, &member_path(&member.id, "longitudinal")),
                        l(
                            &format!("Place the bars of {} farther from the exposed face: mean axis distance from {:.0} mm to at least {:.0} mm.", member.id, distance * 1000.0, a_req * 1000.0),
                            &format!("Stäbe von {} weiter von der beflammten Seite anordnen: mittlerer Achsabstand von {:.0} mm auf mindestens {:.0} mm.", member.id, distance * 1000.0, a_req * 1000.0),
                        ),
                    )),
                }
            }
            let joint: Vec<String> = short.iter().filter(|remedy| remedy.applicable).map(|remedy| remedy.target.path.clone()).collect();
            for mut remedy in short {
                if remedy.applicable && joint.len() > 1 {
                    remedy.options = joint.clone();
                }
                fa = fa.remedy(remedy);
            }
        }
'''
    open(path, "w", encoding="utf-8").write(text[:start] + new + text[end:])

def en1994(root):
    path = f"{root}/{N}/🧩️en1994/{S}/💡️inferences/🧮️compliance/🏗️beams/🦀️.rs"
    edit(path, '''        if as_fix.is_none() && s_fix.is_none() {
            ck = ck.remedy(Remedy::at_least(bref(b, "asHoggingM2PerM"), area(b.as_hogging_m2_per_m), area(0.05), lc("Provide the maximum practical hogging reinforcement and reduce the bar spacing.", "Maximale praktische Stützbewehrung vorsehen und Stababstand verringern.")));
        }
''', '''        if as_fix.is_none() && s_fix.is_none() {
            let spacing = (1..=(b.bar_spacing_m / 0.025).floor() as u32).rev().map(|n| 0.025 * f64::from(n)).find(|s| feasible(0.05, *s));
            if let Some(s_req) = spacing {
                let (mut lo, mut hi) = (b.as_hogging_m2_per_m, 0.05);
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if feasible(mid, s_req) { hi = mid } else { lo = mid }
                }
                let joint = vec![bpath(b, "asHoggingM2PerM"), bpath(b, "barSpacingM")];
                let mut reinforce = Remedy::at_least(bref(b, "asHoggingM2PerM"), area(b.as_hogging_m2_per_m), area(hi), lc(format!("Provide ≥ {:.0} mm²/m hogging reinforcement together with the smaller bar spacing.", hi * 1e6), format!("≥ {:.0} mm²/m Stützbewehrung zusammen mit dem kleineren Stababstand vorsehen.", hi * 1e6)));
                let mut closer = Remedy::at_most(bref(b, "barSpacingM"), length(b.bar_spacing_m), length(s_req), lc(format!("Reduce the bar spacing to ≤ {:.0} mm together with the added reinforcement.", s_req * 1e3), format!("Stababstand zusammen mit der zusätzlichen Bewehrung auf ≤ {:.0} mm verringern.", s_req * 1e3)));
                reinforce.options = joint.clone();
                closer.options = joint;
                ck = ck.remedy(reinforce).remedy(closer);
            } else {
                ck = ck.remedy(Remedy::advisory(bref(b, "asHoggingM2PerM"), lc("No hogging reinforcement and bar spacing satisfies the crack limit: revise the section.", "Keine Stützbewehrung mit Stababstand erfüllt die Rissgrenze: den Querschnitt überarbeiten.")));
            }
        }
''')

def din18599(root):
    edit(f"{root}/🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🧪️tests/🚦️compliance-gate/🦀️.rs", """            ("noncompliant_detached", semio_s_artifact_norm_din18599_examples::noncompliant_detached::PRIMARY_TEXT),
""", """            ("noncompliant_detached", semio_s_artifact_norm_din18599_examples::noncompliant_detached::PRIMARY_TEXT),
            ("cooled_office", semio_s_artifact_norm_din18599_examples::cooled_office::PRIMARY_TEXT),
""")

def en1999_row(root):
    fire = f"{root}/{N}/🪶️en1999/{S}/💡️inferences/⚖️checks/🔥️fire-fatigue-checks/🦀️.rs"
    edit(fire, """        let rests_on = [factors.as_slice(), rows.as_slice()].concat();
""", """        let rests_on = [factors.as_slice(), rows.as_slice()].concat();
        let row = if id.contains(".fire.buckling.") { 1 } else if id.contains(".fire.ltb.") { 2 } else { 0 };
""")

GROUPS = {"en1999-row": en1999_row, "din18599": din18599, "en1992": en1992, "en1994": en1994, "en1996": en1996, "en1999": en1999}
root = sys.argv[1]
for name in sys.argv[2:] or list(GROUPS):
    GROUPS[name](root)
    print("applied", name)
