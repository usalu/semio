import re,sys
S=sys.argv[1].rstrip('/')+'/'; I=S+'🧬️schema/💡️inferences/'
rd=lambda p:open(p,encoding='utf-8').read()
def wr(p,t): open(p,'w',encoding='utf-8').write(t)
def ed(p,*subs):
    t=rd(p)
    for a,b in subs:
        assert t.count(a)==1,(p[-60:],t.count(a),a[:120]); t=t.replace(a,b)
    wr(p,t)
def cut(p,start,end,new=''):
    t=rd(p); i=t.index(start); assert t.count(start)==1,start; j=t.index(end,i)+len(end); wr(p,t[:i]+new+t[j:])
# formulas
F=S+'🧬️schema/📐️formulas/🦀️.rs'; C='semio_s_plugin_norm_compliance::ndp_common'
ed(F,('0.0 } else { 0.70 * k_upper / k_lower }','0.0 } else { '+C+'("ndp.en1998.en1.elevation.soft-storey-share") * k_upper / k_lower }'),
 ('lx_m.max(ly_m) / lx_m.min(ly_m) / 4.0','lx_m.max(ly_m) / lx_m.min(ly_m) / '+C+'("ndp.en1998.en1.plan.slenderness-max")'),
 ('setback_ratio.max(0.0) / 0.20 }','setback_ratio.max(0.0) / '+C+'("ndp.en1998.en1.elevation.setback-max") }'),
 ('''    /// 🧵 Moment-curvature points of the fibre section''','''    /// 📉 Whether θ_y rests on the linear cracked section beyond its range: the fibre section has no response, so the closed form supplies φ_y, and the concrete stress it gives at yield exceeds f_c or is undefined.
    pub fn beyond_linear_section(m: &RcMember, k: &AnnexA) -> bool {
        m.section_response(k).is_none() && !(concrete_stress_ratio_at_yield(m, k.steel_modulus_mpa) <= 1.0)
    }

    /// 🧵 Moment-curvature points of the fibre section'''))
# helper
H=S+'🧬️schema/🕳️inputs/🦀️.rs'
wr(H,rd(H).rstrip('\n')+'''

/// 🧭️ Leaves `check` open because the calculation model does not cover the case, with the reason; a check that already fails must not be passed in.
pub fn outside_model(check: CheckBuilder, reason: LocalizedCopy) -> CheckBuilder {
    check.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
        format!("Outside the range of the calculation model: {} The check is neither passed nor failed.", reason.en),
        format!("Außerhalb des Gültigkeitsbereichs des Rechenmodells: {} Der Nachweis gilt weder als erfüllt noch als nicht erfüllt.", reason.de),
    ))
}
''')
# 1 and 2: ductility
D=I+'🌍️full-seismic-check/🧱️system-checks/🔗️ductility-and-masonry/🦀️.rs'
def block(p,marker,opener,closer,new=''):
    t=rd(p); i=t.rindex(opener,0,t.index(marker)); j=t.index(closer,t.index(marker))+len(closer); assert t.count(marker)==1; wr(p,t[:i]+new+t[j:])
block(D,'.rc.rhoPrimeAbs"','            {\n','                report.push(c.build());\n            }\n')
block(D,'.rc.noSteelClass"','            {\n','                report.push(sc.build());\n            }\n\n')
t=rd(D); i=t.index('                .utilization(q_dim(member.omega_wd), q_dim(0.30))'); i=t.rindex('                let mut c = CheckResult::assess(',0,i); j=t.index('                report.push(c.build());\n',i)+len('                report.push(c.build());\n')
wr(D,t[:i]+'''                report.push(
                    CheckResult::assess(
                        format!("en1998.1.{bid}.{}.member.{}.rc.omegaWdBeam", system.id, member.id),
                        "DIN EN 1998-1",
                        ClauseId::new("EN 1998-1", "1", "5.4.3.2.2"),
                        SubjectRef::new(bid, format!("{mpath}.omegaWd"), lc(&member.id, &member.id)),
                        lc("RC beam confinement ω_wd (recorded)", "Stahlbetonbalken-Umschnürung ω_wd (dokumentiert)"),
                    )
                    .informative(q_dim(member.omega_wd))
                    .annex(annex)
                    .explanation(lc(
                        &format!("ω_wd={:.3} as entered; no limit for beams is known to this repository", member.omega_wd),
                        &format!("ω_wd={:.3} wie eingegeben; diesem Repository ist keine Grenze für Balken bekannt", member.omega_wd),
                    ))
                    .build(),
                );
'''+t[j:])
ed(D,('                let ok = ratio + 1e-12 >= 0.5;','                let share = semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.rc.beam.compression-steel-share");\n                let ok = ratio + 1e-12 >= share;'),
 ('lc("Beam ρ′/ρ ≥ 0.5", "Träger ρ′/ρ ≥ 0.5")','lc(&format!("Beam ρ′/ρ ≥ {share}"), &format!("Träger ρ′/ρ ≥ {share}"))'),
 ('.minimum(q_dim(ratio), q_dim(0.5))\n                .annex(annex)','.minimum(q_dim(ratio), q_dim(share))\n                .annex(annex)\n                .ndp("ndp.en1998.en1.rc.beam.compression-steel-share")'),
 ('let req = 0.5 * member.rho;','let req = share * member.rho;'))
# t1Given, planDims, soft storey
R=I+'🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs'
t=rd(R)
i=t.index('        let (computed, limit) = if using_given'); j=t.index('\n',i)+1; t=t[:i]+t[j:]
i=t.index(' else if using_given && building.t1_given_s > limit {'); j=t.index('} else if !using_given',i); t=t[:i]+' '+t[j+2:]
wr(R,t)
ed(R,('        .utilization(q_len(computed), q_len(limit.max(1e-9)))\n','        .informative(q_len(t1))\n'),
 ('lc("Given fundamental period T₁ against the C_t estimate", "Vorgegebene Eigenperiode T₁ gegen die C_t-Schätzung")','lc("Fundamental period T₁ in use beside the C_t estimate", "Angesetzte Eigenperiode T₁ neben der C_t-Schätzung")'),
 ('with storey stiffness {}; a given period must lie in (0, 1.5·T1(Ct)]"','with storey stiffness {}"'),
 ('mit Geschosssteifigkeit {}; vorgegebene Periode muss in (0, 1,5·T1(Ct)] liegen"','mit Geschosssteifigkeit {}"'))
block(R,'format!("en1998.1.{bid}.planDims")','    {\n','        report.push(c.build());\n    }\n\n')
ed(R,('                let u_x = part_1::soft_storey_utilization(lo.stiffness_x, hi.stiffness_x);\n                let u_y = part_1::soft_storey_utilization(lo.stiffness_y, hi.stiffness_y);\n',
      '                let ((share, mass_limit, u_x, u_y), limit_ndps) = record_ndp_reads(|| {\n                    (\n                        semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.elevation.soft-storey-share"),\n                        semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.elevation.mass-ratio-max"),\n                        part_1::soft_storey_utilization(lo.stiffness_x, hi.stiffness_x),\n                        part_1::soft_storey_utilization(lo.stiffness_y, hi.stiffness_y),\n                    )\n                });\n'),
 ('u_x.max(u_y).max(m_ratio / 1.50)','u_x.max(u_y).max(m_ratio / mass_limit)'),
 ('&format!("0.70·k_hi/k_lo: x={u_x:.3}, y={u_y:.3} (≤1: lower storey not softer than 0.70 of the upper), m_hi/m_lo={m_ratio:.3} (≤1.50)")','&format!("{share}·k_hi/k_lo: x={u_x:.3}, y={u_y:.3} (≤1: lower storey not softer than {share} of the upper), m_hi/m_lo={m_ratio:.3} (≤{mass_limit})")'),
 ('&format!("0,70·k_oben/k_unten: x={u_x:.3}, y={u_y:.3} (≤1: unteres Geschoss nicht weicher als 0,70 des oberen), m_oben/m_unten={m_ratio:.3} (≤1,50)")','&format!("{share}·k_oben/k_unten: x={u_x:.3}, y={u_y:.3} (≤1: unteres Geschoss nicht weicher als {share} des oberen), m_oben/m_unten={m_ratio:.3} (≤{mass_limit})")'),
 ('lo.stiffness_x, 0.70 * hi.stiffness_x)','lo.stiffness_x, share * hi.stiffness_x)'),('lo.stiffness_y, 0.70 * hi.stiffness_y)','lo.stiffness_y, share * hi.stiffness_y)'),
 ('report.push(ch.ndps(&mass_ndps).build());','report.push(ch.ndps(&limit_ndps).ndps(&mass_ndps).build());'))
# slenderness, setback
B=I+'🌍️full-seismic-check/🧩️building-details/🦀️.rs'
ed(B,('    let slender = part_1::plan_slenderness_utilization(building.plan_width_m, building.plan_length_m);','    let ((slender_max, slender), slender_ndps) = record_ndp_reads(|| (semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.plan.slenderness-max"), part_1::plan_slenderness_utilization(building.plan_width_m, building.plan_length_m)));'),
 ('    let setback = part_1::setback_utilization(building.setback_ratio);','    let ((setback_max, setback), setback_ndps) = record_ndp_reads(|| (semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.elevation.setback-max"), part_1::setback_utilization(building.setback_ratio)));'),
 ('q_dim(if field == "planEnvelopeGapRatio" { 0.05 } else { 0.20 })','q_dim(if field == "planEnvelopeGapRatio" { 0.05 } else { setback_max })'),
 ('q_len(4.0 * building.plan_width_m.min(building.plan_length_m))','q_len(slender_max * building.plan_width_m.min(building.plan_length_m))'),
 ('"planWidthM" => open(check, &plan_needs),\n            _ => check,','"planWidthM" => open(check, &plan_needs).ndps(&slender_ndps),\n            _ => check.ndps(&setback_ndps),'),
 ('report.push(claim.ndps(&recess_ndps).build());','report.push(claim.ndps(&slender_ndps).ndps(&recess_ndps).ndps(&setback_ndps).build());'))
# p-delta
Q=I+'🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs'
ed(Q,('        let mut pdelta = CheckResult::assess(','        let theta_max = semio_s_plugin_norm_compliance::ndp_common("ndp.en1998.en1.p-delta.theta-max");\n        let mut pdelta = CheckResult::assess('),
 ('.utilization(q_dim(theta.min(1e9)), q_dim(0.2))\n        .annex(annex)','.utilization(q_dim(theta.min(1e9)), q_dim(theta_max))\n        .annex(annex)\n        .ndp("ndp.en1998.en1.p-delta.theta-max")'),
 ('q_dim(theta.min(1e9)), q_dim(0.2))]);','q_dim(theta.min(1e9)), q_dim(theta_max))]);'),('        if theta > 0.2 {','        if theta > theta_max {'),
 ('                0.2 * shear_above * storey.height_m / remaining_weight','                theta_max * shear_above * storey.height_m / remaining_weight'),
 ('m so θ≤0.2, the limit','m so θ≤{theta_max}, the limit'),('damit θ≤0.2, der Grenze','damit θ≤{theta_max}, der Grenze'))
# bridge, radiation, slope
E=I+'⚖️part-evaluators/🦀️.rs'
t=rd(E); i=t.index('            let mut pr = CheckResult::assess('); j=t.index('            report.push(pr.build());\n',i)+len('            report.push(pr.build());\n')
t=t[:i]+'''            let path = id_sel("bridges", &bridge.id);
            let pr = CheckResult::assess(
                format!("en1998.2.{}.periodRatio", bridge.id),
                "DIN EN 1998-2",
                ClauseId::new("EN 1998-2", "2", "7.1"),
                SubjectRef::new(&bridge.id, format!("{path}.periodRatio"), lc(&bridge.id, &bridge.id)),
                lc("Isolation period ratio T_isol/T_fixed", "Isolations-Periodenverhältnis T_isol/T_fixed"),
            )
            .informative(q_dim(bridge.period_ratio))
            .annex(annex)
            .explanation(lc(
                &format!("periodRatio={:.3}, from which the behaviour factor q_isol={q_isol:.3} follows", bridge.period_ratio),
                &format!("Periodenverhältnis={:.3}, aus dem der Verhaltensbeiwert q_isol={q_isol:.3} folgt", bridge.period_ratio),
            ));
            report.push(open(pr, &[Need::new(&bridge.id, &path, "periodRatio", "isolation period ratio", "Isolations-Periodenverhältnis", bridge.period_ratio)]).build());
'''+t[j:]
i=t.index('        let ratio_min = 1.5;\n'); j=t.index('        report.push(rd.build());\n',i)+len('        report.push(rd.build());\n')
t=t[:i]+'''        let rd = CheckResult::assess(
            format!("en1998.5.{}.radiationDamping", f.id),
            "DIN EN 1998-5",
            ClauseId::new("EN 1998-5", "5", "5.3"),
            SubjectRef::new(&f.id, format!("{path}.kFoundation"), lc(&f.id, &f.id)),
            lc("Stiffness ratio k_f/k_s and radiation damping", "Steifigkeitsverhältnis k_f/k_s und Abstrahlungsdämpfung"),
        )
        .informative(q_dim(ratio))
        .annex(annex)
        .explanation(lc(
            &format!("k_f/k_s={ratio:.3}, ξ={xi:.3} from k_f/k_s; no other check uses this damping, and no limit of the ratio is known to this repository"),
            &format!("k_f/k_s={ratio:.3}, ξ={xi:.3} aus k_f/k_s; kein anderer Nachweis verwendet diese Dämpfung, und diesem Repository ist keine Grenze des Verhältnisses bekannt"),
        ));
        let stiffnesses = [Need::new(&f.id, &path, "kFoundation", "stiffness of the foundation", "Steifigkeit der Gründung", f.k_foundation), Need::new(&f.id, &path, "kSoil", "stiffness of the soil", "Steifigkeit des Bodens", f.k_soil)];
        report.push(open(rd, &stiffnesses).build());
'''+t[j:]
wr(E,t)
ed(E,('    let ids = ["ndp.en1998.en5.slope.horizontal-factor", avg_id,','    let least = semio_s_plugin_norm_compliance::ndp_number("ndp.en1998.en5.slope.min-safety-factor", annex);\n    let ids = ["ndp.en1998.en5.slope.min-safety-factor", "ndp.en1998.en5.slope.horizontal-factor", avg_id,'),
 ('clause(), subject, title).minimum(q_dim(fos), q_dim(1.0))','clause(), subject, title).minimum(q_dim(fos), q_dim(least))'),
 ('&format!("F_s={fos:.3} ≥ 1.0 (Bishop','&format!("F_s={fos:.3} against {least} (Bishop'),('&format!("F_s={fos:.3} ≥ 1,0 (Bishop','&format!("F_s={fos:.3} gegen {least} (Bishop'),
 ('.least().is_none_or(|f| f >= 1.0);\n    if fos < 1.0 {','.least().is_none_or(|f| f >= least);\n    if fos < least {'),
 ('bounds::centres_beyond_plan(document, annex).into_iter().for_each(|check| report.push(check));','bounds::contradictions(document, annex).into_iter().for_each(|check| report.push(check));'))
# 3 piles
G=I+'🌊️geotechnical-details/🦀️.rs'
t=rd(G); i=t.index('    if !inertial.long {\n'); j=t.index('    report.push(length.build());\n',i)
t=t[:i]+'''    let short = lc(
        &format!("the closed form of the long pile needs β L ≥ π, here β L = {:.2}, so the pile must be analysed with its real length and toe condition.", inertial.beta * f.pile_length_m),
        &format!("die geschlossene Lösung des langen Pfahls braucht β L ≥ π, hier β L = {:.2}; der Pfahl ist mit seiner wirklichen Länge und Fußbedingung zu berechnen.", inertial.beta * f.pile_length_m),
    );
    if !inertial.long {
        length = outside_model(length, short.clone()).remedy(Remedy::advisory(subject("pileLengthM"), lc("Analyse the pile as a short pile; this program only knows the long one.", "Pfahl als kurzen Pfahl berechnen; dieses Programm kennt nur den langen.")));
    }
'''+t[j:]
wr(G,t)
t=rd(G); i=t.index('    } else {\n        moment = confirm(moment, &[need("pileHeadShearN"')
t=t[:i]+'''    } else if !inertial.long {
        moment = outside_model(moment, short);
'''+t[i:]; wr(G,t)
L=I+'🫧️liquefaction-checks/🦀️.rs'
ed(L,('    let l_eff = effective(f.pile_diameter_m);\n','''    let l_eff = effective(f.pile_diameter_m);
    let beta_l = semio_s_artifact_norm_en1998_schema::part_5::pile_beta_per_m(f.pile_modulus_pa, f.pile_diameter_m, f.pile_subgrade_modulus_n_m3) * f.pile_length_m;
    let short = (beta_l < std::f64::consts::PI).then(|| {
        lc(
            &format!("the depth to fixity c/β holds for a long pile with β L ≥ π, here β L = {beta_l:.2}."),
            &format!("die Einspanntiefe c/β gilt für den langen Pfahl mit β L ≥ π, hier β L = {beta_l:.2}."),
        )
    });
'''),
 ('''"Pfahldurchmesser vergrößern, bis d''','''"Pfahldurchmesser vergrößern, bis d'''))
t=rd(L); i=t.index('        let n_cr = buckling(f.pile_diameter_m);'); k='        report.push(check.build());\n'
a=t.index(k,i); assert t[:a].endswith('        }\n'); t=t[:a-len('        }\n')]+'        } else if let Some(reason) = &short {\n            check = outside_model(check, reason.clone());\n        }\n'+t[a:]
a=t.index(k,t.index('        let m_ed = hazard::pile_unsupported_moment_nm(')); assert t[:a].endswith('        }\n'); t=t[:a-len('        }\n')]+'        } else if let Some(reason) = short {\n            check = outside_model(check, reason);\n        }\n'+t[a:]
wr(L,t)
# 3 chord rotation
K=I+'🪨️part-details/🦀️.rs'
ed(K,('    /// 📐️ The capacity of the limit state from the section alone','''    /// 📉 The reason why θ_y of the section lies outside its model, `None` while the fibre section or the linear section within its range supplies it.
    pub fn beyond_model(&self) -> Option<LocalizedCopy> {
        self.member.filter(|m| part_3::beyond_linear_section(m, &self.coefficients)).map(|_| {
            lc(
                "the fibre section has no solution and the linear cracked section that replaces it exceeds f_c at yield, so θ_y of the section is not reliable.",
                "der Faserquerschnitt hat keine Lösung, und der ersatzweise lineare gerissene Querschnitt überschreitet beim Fließen f_c, daher ist θ_y des Querschnitts nicht belastbar.",
            )
        })
    }

    /// 📐️ The capacity of the limit state from the section alone'''),
 ('''        check = check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
    }
    report.push(check.ndp("ndp.en1998.en3.chord-rotation.sd-factor")''','''        check = check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
    } else if let Some(reason) = capacity.beyond_model().filter(|_| dl && !direct && demand > 0.0) {
        check = outside_model(check, reason);
    }
    report.push(check.ndp("ndp.en1998.en3.chord-rotation.sd-factor")'''))
t=rd(K); i=t.index('    let mut linear = CheckResult::assess('); e='    report.push(linear.ndps(capacity_ndps).build());\n'; j=t.index(e,i)
seg=t[i:j]; a=seg.index('        .utilization('); 
new=seg[:a].replace('let mut linear','let linear')+'''        .annex(annex);
    let linear = match capacity.beyond_model() {
        Some(reason) => outside_model(linear, reason).remedy(Remedy::advisory(SubjectRef::new(&a.id, format!("{path}.chordRotationYieldRad"), lc("Yield chord rotation θ_y", "Fließ-Sehnendrehwinkel θ_y")), lc("Enter θ_y from a separate section analysis.", "θ_y aus einer gesonderten Querschnittsberechnung eingeben."))),
        None if response.is_some() => linear.informative(q_dim(if stress.is_finite() { stress } else { 0.0 })).explanation(lc(
            &format!("σ_c/f_c at yield = {stress:.2} of the linear cracked section, which is not used: φ_y comes from the fibre section"),
            &format!("σ_c/f_c beim Fließen = {stress:.2} des linearen gerissenen Querschnitts, der nicht verwendet wird: φ_y stammt aus dem Faserquerschnitt"),
        )),
        None => linear.utilization(q_dim(stress), q_dim(1.0)).explanation(lc(&format!("σ_c/f_c at yield = {stress:.2}: the linear cracked section holds"), &format!("σ_c/f_c beim Fließen = {stress:.2}: der lineare gerissene Querschnitt gilt"))),
    };
'''
wr(K,t[:i]+new+t[j:])
Y=I+'🏚️assessment-checks/🦀️.rs'
ed(Y,('        check = cyclic_shear_remedy(check, annex, a, &path);\n    }\n','        check = cyclic_shear_remedy(check, annex, a, &path);\n    } else if let Some(reason) = part_details::chord_capacity(annex, a).beyond_model() {\n        check = outside_model(check, reason);\n    }\n'))
# 4 input errors
U=S+'🧬️schema/🕳️inputs/📏️bounds/🦀️.rs'
t=rd(U); i=t.index('/// 🎯️ One failing check per storey and direction'); t=t[:i]+'''/// 🚫️ One failing check for entries that contradict each other or cannot be meant, with the finding and what to correct.
fn input_error(annex: AnnexChoice, kind: &str, entity: &str, path: &str, label: LocalizedCopy, title: LocalizedCopy, finding: LocalizedCopy, action: LocalizedCopy) -> CheckResult {
    let subject = SubjectRef::new(entity, path, label);
    CheckResult::assess(format!("en1998.integrity.{kind}.{path}"), "EN 1998 integrity", ClauseId::new("EN 1998", "§2", kind), subject.clone(), title).annex(annex).evidence_only(CheckStatus::Fail).explanation(finding).remedy(Remedy::advisory(subject, action)).build()
}

/// 📐️ Least plan side [m] that can be meant as the side of a building.
const LEAST_PLAN_SIDE_M: f64 = 0.01;

/// 🚫️ Every contradiction between entries of the document: centres farther apart than the plan allows, plan sides no building has and a steel section class on a reinforced concrete member.
pub fn contradictions(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    [centres_beyond_plan(document, annex), implausible_plan_sides(document, annex), steel_classes_on_concrete(document, annex)].concat()
}

/// 📐️ One failing check per entered plan side below [`LEAST_PLAN_SIDE_M`]; a side of zero is a missing entry, which the checks that need it report themselves.
fn implausible_plan_sides(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    let sides = document.buildings.iter().flat_map(|b| [(b, "planWidthM", "Plan width Lx", "Grundrissbreite Lx", b.plan_width_m), (b, "planLengthM", "Plan length Ly", "Grundrisslänge Ly", b.plan_length_m)]);
    sides
        .filter(|(.., side)| *side != 0.0 && *side < LEAST_PLAN_SIDE_M)
        .map(|(b, field, en, de, side)| {
            input_error(
                annex,
                "plan",
                &b.id,
                &format!("buildings[id={}].{field}", b.id),
                LocalizedCopy::new(en, de),
                LocalizedCopy::new("Plan dimensions of a building", "Grundrissabmessungen eines Gebäudes"),
                LocalizedCopy::new(format!("{en} = {side} m cannot be the side of a building."), format!("{de} = {side} m kann keine Gebäudeseite sein.")),
                LocalizedCopy::new("Enter the plan dimension in metres.", "Grundrissabmessung in Metern eingeben."),
            )
        })
        .collect()
}

/// 🔩 One failing check per reinforced concrete member that carries a steel section class.
fn steel_classes_on_concrete(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    let members = document.buildings.iter().flat_map(|b| b.members.iter().map(move |m| (b, m)));
    members
        .filter(|(_, m)| m.material == StructuralMaterial::Rc && m.steel_section_class != 0)
        .map(|(b, m)| {
            input_error(
                annex,
                "steelClass",
                &b.id,
                &format!("buildings[id={}].members[id={}].steelSectionClass", b.id, m.id),
                LocalizedCopy::new("Steel section class", "Stahl-Querschnittsklasse"),
                LocalizedCopy::new("No steel section class on a reinforced concrete member", "Keine Stahl-Querschnittsklasse an einem Stahlbetonbauteil"),
                LocalizedCopy::new(format!("The member {} is of reinforced concrete but has the steel section class {}.", m.id, m.steel_section_class), format!("Das Bauteil {} ist aus Stahlbeton, hat aber die Stahl-Querschnittsklasse {}.", m.id, m.steel_section_class)),
                LocalizedCopy::new("Clear the steel section class or correct the material.", "Stahl-Querschnittsklasse leeren oder den Werkstoff berichtigen."),
            )
        })
        .collect()
}

'''+t[i:].replace('pub fn centres_beyond_plan','fn centres_beyond_plan')
a=t.index('                let path = format!("buildings[id={}].storeys[id={}].{field}"'); b=t.index('                );\n',a)+len('                );\n')
t=t[:a]+'''                out.push(input_error(
                    annex,
                    "centre",
                    &building.id,
                    &format!("buildings[id={}].storeys[id={}].{field}", building.id, storey.id),
                    LocalizedCopy::new("Centre of mass", "Massenmittelpunkt"),
                    LocalizedCopy::new("Centres of mass and stiffness within the plan", "Massen- und Steifigkeitsmittelpunkt innerhalb des Grundrisses"),
                    LocalizedCopy::new(
                        format!("The centres of mass and stiffness are {offset:.3} m apart, more than half the plan side of {side:.3} m."),
                        format!("Massen- und Steifigkeitsmittelpunkt liegen {offset:.3} m auseinander, mehr als die halbe Grundrissseite von {side:.3} m."),
                    ),
                    LocalizedCopy::new("Correct the centre of mass, the centre of stiffness or the plan dimensions.", "Massenmittelpunkt, Steifigkeitsmittelpunkt oder Grundrissabmessungen berichtigen."),
                ));
'''+t[b:]
wr(U,t); ed(U,('use semio_s_artifact_norm_en1998_model::En1998Snapshot;','use semio_s_artifact_norm_en1998_model::{En1998Snapshot, StructuralMaterial};'))
ed(I+'🧰️seismic-helpers/🦀️.rs',('inputs::{confirm, open, require, Need};','inputs::{confirm, open, outside_model, require, Need};'))
ed(Y,('part_details::chord_capacity(annex, a).beyond_model()','semio_s_plugin_norm_compliance::record_ndp_reads(|| part_details::chord_capacity(annex, a)).0.beyond_model()'))
