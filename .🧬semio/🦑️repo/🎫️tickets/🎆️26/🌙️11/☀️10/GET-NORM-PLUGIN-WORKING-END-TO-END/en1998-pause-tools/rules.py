import sys
S=sys.argv[1]
def ed(p,*s):
    t=open(S+p,encoding='utf-8').read()
    for a,b in s: assert t.count(a)==1,(p,t.count(a),a[:160]); t=t.replace(a,b)
    open(S+p,'w',encoding='utf-8').write(t)
ed('🧬️schema/📐️formulas/🦀️.rs',
("""the smaller of the entered value over CF and γ_el and the Annex A value of the section with the strengths over CF; `yield_entered` and `ultimate_entered` tell which of the two governs, `member` is the section of the derived values.""",
 """the capacity after a retrofit with a source, else the smaller of the entered value over CF and γ_el and the Annex A value of the section with the strengths over CF; `yield_entered` and `ultimate_entered` tell which of the two governs, `yield_retrofit` and `ultimate_retrofit` whether the retrofit replaces both, `member` is the section of the derived values."""),
("""        pub ultimate_entered: bool,
        pub member: Option<RcMember>,
    }
""","""        pub ultimate_entered: bool,
        pub yield_retrofit: bool,
        pub ultimate_retrofit: bool,
        pub member: Option<RcMember>,
    }
"""),
("""        let entered = |rad: f64| (rad > 0.0).then(|| design_capacity_n(rad, cf, a.gamma_el));
        let (yield_rad, yield_entered) = governing_capacity(entered(a.chord_rotation_yield_rad), member.map(|m| chord_rotation_yield_rad(&m, k)));
        let (ultimate_rad, ultimate_entered) = governing_capacity(entered(a.chord_rotation_ultimate_rad), member.map(|m| chord_rotation_ultimate_rad(&m, a.gamma_el, k)));
        DesignCapacities { yield_rad, ultimate_rad, yield_entered, ultimate_entered, member }
""","""        let entered = |rad: f64| (rad > 0.0).then(|| design_capacity_n(rad, cf, a.gamma_el));
        let retrofitted = |rad: f64| entered(rad).filter(|_| !a.retrofit_capacity_source.trim().is_empty());
        let (yield_retrofit, ultimate_retrofit) = (retrofitted(a.retrofit_chord_rotation_yield_rad), retrofitted(a.retrofit_chord_rotation_ultimate_rad));
        let (yield_rad, yield_entered) = yield_retrofit.map_or_else(|| governing_capacity(entered(a.chord_rotation_yield_rad), member.map(|m| chord_rotation_yield_rad(&m, k))), |rad| (rad, false));
        let (ultimate_rad, ultimate_entered) = ultimate_retrofit.map_or_else(|| governing_capacity(entered(a.chord_rotation_ultimate_rad), member.map(|m| chord_rotation_ultimate_rad(&m, a.gamma_el, k))), |rad| (rad, false));
        DesignCapacities { yield_rad, ultimate_rad, yield_entered, ultimate_entered, yield_retrofit: yield_retrofit.is_some(), ultimate_retrofit: ultimate_retrofit.is_some(), member }
"""))
CAP='an entered capacity above the one of the section does not count.'; CAPD='eine eingegebene Kapazität über der des Querschnitts zählt nicht.'
ed('🧬️schema/💡️inferences/🪨️part-details/🦀️.rs',
('/// 🔧 Design chord rotation capacities of an assessment, the smaller of the entered and the derived value each (`part_3::design_capacities`), with the coefficients and the confidence factor they rest on.',
 '/// 🔧 Design chord rotation capacities of an assessment, the one after a retrofit with a source or the smaller of the entered and the derived value each (`part_3::design_capacities`), with the coefficients and the confidence factor they rest on.'),
("""    pub ultimate_entered: bool,
    pub member: Option<part_3::RcMember>,
""","""    pub ultimate_entered: bool,
    pub yield_retrofit: bool,
    pub ultimate_retrofit: bool,
    pub member: Option<part_3::RcMember>,
"""),
("""impl ChordCapacity {
""","""impl ChordCapacity {
    /// 🔧 Whether the capacity of the limit state is the one after the retrofit.
    fn retrofitted(&self, ls: &str) -> bool {
        if limits_damage(ls) { self.yield_retrofit } else { self.ultimate_retrofit }
    }

"""),
("""pub fn chord_capacity(annex""","""/// 🟢 Whether the limit state is damage limitation, whose capacity is the yield chord rotation.
fn limits_damage(ls: &str) -> bool {
    ls.starts_with("dl") || ls.starts_with("damage")
}

/// 🔧 The entry after the retrofit that the limit state needs: its field and its value.
fn retrofit_entry(a: &semio_s_artifact_norm_en1998_model::En1998Assessment, ls: &str) -> (&'static str, f64) {
    if limits_damage(ls) { ("retrofitChordRotationYieldRad", a.retrofit_chord_rotation_yield_rad) } else { ("retrofitChordRotationUltimateRad", a.retrofit_chord_rotation_ultimate_rad) }
}

/// 🧾 The retrofit remedy: the source while a value after the retrofit has none, else the value itself.
fn retrofit_remedy(a: &semio_s_artifact_norm_en1998_model::En1998Assessment, path: &str, ls: &str) -> Remedy {
    let (field, value) = retrofit_entry(a, ls);
    if value > 0.0 && a.retrofit_capacity_source.trim().is_empty() {
        Remedy::advisory(SubjectRef::new(&a.id, format!("{path}.retrofitCapacitySource"), lc("Source of the capacity after the retrofit", "Quelle der Tragfähigkeit nach der Ertüchtigung")), lc("Name the source of the chord rotation after the retrofit (test report, approval or calculation); without it the value does not count.", "Quelle des Sehnendrehwinkels nach der Ertüchtigung angeben (Prüfbericht, Zulassung oder Berechnung); ohne sie zählt der Wert nicht."))
    } else {
        Remedy::advisory(SubjectRef::new(&a.id, format!("{path}.{field}"), lc("Chord rotation capacity after the retrofit", "Sehnendrehwinkel-Kapazität nach der Ertüchtigung")), lc("Retrofit the member (jacket, FRP) and enter its chord rotation capacity after the retrofit together with the source.", "Bauteil ertüchtigen (Mantel, FRP) und seine Sehnendrehwinkel-Kapazität nach der Ertüchtigung mit der Quelle eingeben."))
    }
}

pub fn chord_capacity(annex"""),
('    let part_3::DesignCapacities { yield_rad, ultimate_rad, yield_entered, ultimate_entered, member } = part_3::design_capacities(a, &coefficients, cf);\n    ChordCapacity { yield_rad, ultimate_rad, yield_entered, ultimate_entered, member, coefficients, cf }',
 '    let part_3::DesignCapacities { yield_rad, ultimate_rad, yield_entered, ultimate_entered, yield_retrofit, ultimate_retrofit, member } = part_3::design_capacities(a, &coefficients, cf);\n    ChordCapacity { yield_rad, ultimate_rad, yield_entered, ultimate_entered, yield_retrofit, ultimate_retrofit, member, coefficients, cf }'),
('capacity of the limit state, the smaller of the entered one and the one derived from the member section by EN 1998-3 Annex A.','capacity of the limit state: the one after a retrofit with a source, which is never verified beyond an unverified basis, else the smaller of the entered one and the one derived from the member section by EN 1998-3 Annex A.'),
('&& !section_entered && a.chord_rotation_yield_rad <= 0.0 && a.chord_rotation_ultimate_rad <= 0.0 {','&& !section_entered && [a.chord_rotation_yield_rad, a.chord_rotation_ultimate_rad, a.retrofit_chord_rotation_yield_rad, a.retrofit_chord_rotation_ultimate_rad].iter().all(|rad| *rad <= 0.0) {'),
("""    let path = id_sel("assessments", &a.id);
    let dl = ls.starts_with("dl") || ls.starts_with("damage");
    let direct""","""    let path = id_sel("assessments", &a.id);
    let (dl, retrofitted) = (limits_damage(&ls), capacity.retrofitted(&ls));
    let direct"""),
("""    let (basis_en, basis_de) = match (capacity.member.is_some(), direct, entered) {
        (true, true, _) => ("entered value, smaller than the one derived from the section", "eingegebener Wert, kleiner als der aus dem Querschnitt abgeleitete"),
        (true, false, true) => ("derived from the section by Annex A, smaller than the entered value", "aus dem Querschnitt nach Anhang A abgeleitet, kleiner als der eingegebene Wert"),
        (true, false, false) => ("derived from the section by Annex A", "aus dem Querschnitt nach Anhang A abgeleitet"),
        _ => ("direct input", "direkte Eingabe"),
    };
    let field = if direct""","""    let (basis_en, basis_de) = match (capacity.member.is_some(), direct, entered) {
        _ if retrofitted => (format!("value after the retrofit, source “{}”, which the program cannot check", a.retrofit_capacity_source.trim()), format!("Wert nach der Ertüchtigung, Quelle „{}“, die das Programm nicht prüfen kann", a.retrofit_capacity_source.trim())),
        (true, true, _) => ("entered value, smaller than the one derived from the section".to_owned(), "eingegebener Wert, kleiner als der aus dem Querschnitt abgeleitete".to_owned()),
        (true, false, true) => ("derived from the section by Annex A, smaller than the entered value".to_owned(), "aus dem Querschnitt nach Anhang A abgeleitet, kleiner als der eingegebene Wert".to_owned()),
        (true, false, false) => ("derived from the section by Annex A".to_owned(), "aus dem Querschnitt nach Anhang A abgeleitet".to_owned()),
        _ => ("direct input".to_owned(), "direkte Eingabe".to_owned()),
    };
    let (basis_en, basis_de) = if !retrofitted && retrofit_entry(a, &ls).1 > 0.0 { (format!("{basis_en}; the value after the retrofit has no source and does not count"), format!("{basis_de}; der Wert nach der Ertüchtigung hat keine Quelle und zählt nicht")) } else { (basis_en, basis_de) };
    let field = if retrofitted { retrofit_entry(a, &ls).0 } else if direct"""),
("""    if demand > design {
        check = chord_rotation_remedies(check, a, &capacity, &path, &ls, sd_factor);
    }
""","""    if demand > design {
        check = chord_rotation_remedies(check, a, &capacity, &path, &ls, sd_factor);
        if !retrofitted {
            check = check.remedy(retrofit_remedy(a, &path, &ls));
        }
    } else if retrofitted {
        check = check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);
    }
"""),
("""    let dl = ls.starts_with("dl") || ls.starts_with("damage");
    let direct = if dl { capacity.yield_entered } else { capacity.ultimate_entered };
    let demand = a.chord_rotation_demand_rad.abs();
    if let (Some""","""    let dl = limits_damage(ls);
    let direct = if dl { capacity.yield_entered } else { capacity.ultimate_entered };
    let demand = a.chord_rotation_demand_rad.abs();
    let required = demand * capacity.cf * a.gamma_el / if ls.starts_with("sd") || ls.starts_with("significant") { sd_factor } else { 1.0 };
    if capacity.retrofitted(ls) {
        let (field, current) = retrofit_entry(a, ls);
        return check.remedy(Remedy::at_least(
            SubjectRef::new(&a.id, format!("{path}.{field}"), lc("Chord rotation capacity after the retrofit", "Sehnendrehwinkel-Kapazität nach der Ertüchtigung")),
            q_dim(current),
            q_dim(required),
            lc("Strengthen the retrofit until its chord rotation capacity reaches the demand, or reduce the demand.", "Ertüchtigung verstärken, bis ihre Sehnendrehwinkel-Kapazität die Einwirkung erreicht, oder die Einwirkung verringern."),
        ));
    }
    if let (Some"""),
('lc("Reduce the demand (stiffen, isolate or lighten the building), or retrofit the member and enter the section after the retrofit; '+CAP+'", "Einwirkung verringern (Gebäude aussteifen, isolieren oder erleichtern) oder das Bauteil ertüchtigen und den Querschnitt nach der Ertüchtigung eingeben; '+CAPD+'"),\n        ));',
 'lc("Reduce the demand: stiffen, isolate or lighten the building.", "Einwirkung verringern: Gebäude aussteifen, isolieren oder erleichtern."),\n        ));'),
("""    let factor = if ls.starts_with("sd") || ls.starts_with("significant") { sd_factor } else { 1.0 };
    let required = demand * capacity.cf * a.gamma_el / factor;
    let (field""","""    let (field"""),
("""            .informative(q_dim(capacity.ultimate_rad))
""","""            .informative(q_dim(ultimate_rad))
"""),
("""    let subject = || SubjectRef::new(&a.id, format!("{path}.sectionDepthM"), lc(&a.id, &a.id));
    report.push(""","""    let subject = || SubjectRef::new(&a.id, format!("{path}.sectionDepthM"), lc(&a.id, &a.id));
    let (yield_rad, ultimate_rad) = (part_3::chord_rotation_yield_rad(member, k), part_3::chord_rotation_ultimate_rad(member, a.gamma_el, k));
    report.push("""),
('α {alpha:.3}, ρ_sx {rho_sx:.5}, θ_um {:.5} rad (strengths over CF {:.2}, γ_el {:.2})", m_y, phi_u, m_u, capacity.yield_rad, capacity.ultimate_rad, capacity.cf','α {alpha:.3}, ρ_sx {rho_sx:.5}, θ_um {:.5} rad (strengths over CF {:.2}, γ_el {:.2})", m_y, phi_u, m_u, yield_rad, ultimate_rad, capacity.cf'),
('α {alpha:.3}, ρ_sx {rho_sx:.5}, θ_um {:.5} rad (Festigkeiten über CF {:.2}, γ_el {:.2})", m_y, phi_u, m_u, capacity.yield_rad, capacity.ultimate_rad, capacity.cf','α {alpha:.3}, ρ_sx {rho_sx:.5}, θ_um {:.5} rad (Festigkeiten über CF {:.2}, γ_el {:.2})", m_y, phi_u, m_u, yield_rad, ultimate_rad, capacity.cf'),
("""            if let Some(limit) = capacity.of_section(state, a.gamma_el, sd_factor).filter(|limit| *limit < required_theta) {
                check = check.remedy(Remedy { applicable: false, ..Remedy::one_of(
                    SubjectRef::new(&a.id, format!("{path}.sectionDepthM"), lc("Member section", "Bauteilquerschnitt")),
                    Vec::new(),
                    lc(&format!("The section reaches {limit:.5} rad, {required_theta:.5} rad are needed: retrofit the critical members and enter the section after the retrofit; an entered capacity above the one of the section does not count."), &format!("Der Querschnitt erreicht {limit:.5} rad, nötig sind {required_theta:.5} rad: maßgebende Bauteile ertüchtigen und den Querschnitt nach der Ertüchtigung eingeben; eine eingegebene Kapazität über der des Querschnitts zählt nicht.")),
                ) });
            } else if required_theta.is_finite() && factor > 0.0 {
                check = check.remedy(Remedy::at_least(
                    SubjectRef::new(&a.id, format!("{path}.chordRotationUltimateRad"), lc("Chord rotation capacity θ_um", "Sehnendrehwinkel-Kapazität θ_um")),
                    q_dim(a.chord_rotation_ultimate_rad),""",
"""            if capacity.of_section(state, a.gamma_el, sd_factor).is_some_and(|limit| limit < required_theta) && !retrofitted {
                check = check.remedy(retrofit_remedy(a, &path, state));
            } else if required_theta.is_finite() && factor > 0.0 {
                let (field, current) = if retrofitted { retrofit_entry(a, state) } else { ("chordRotationUltimateRad", a.chord_rotation_ultimate_rad) };
                check = check.remedy(Remedy::at_least(
                    SubjectRef::new(&a.id, format!("{path}.{field}"), lc("Chord rotation capacity θ_um", "Sehnendrehwinkel-Kapazität θ_um")),
                    q_dim(current),"""),
('        if worst.utilisation > 1.0 {\n            let required_theta','        let retrofitted = capacity.retrofitted(state);\n        if worst.utilisation <= 1.0 && retrofitted {\n            check = check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis);\n        }\n        if worst.utilisation > 1.0 {\n            let required_theta'),
)

BR='🧬️schema/💡️inferences/🌍️full-seismic-check/🏢️building-regularity-and-base-shear-checks/🦀️.rs'
OPT='.iter().map(|word| (*word).to_owned()).collect()'
ed(BR,
("""fn stiffness_needs(""","""fn stiffness_needs("""),
("""        let (en, de) = match (building.plan_regular, building.elevation_regular) {
            (true, true) => ("Declared regular""","""        let (method, model) = (building.analysis_method, building.structural_model);
        let method_fault = !building.elevation_regular && method == AnalysisMethodChoice::Lf;
        let model_fault = !building.plan_regular && model == StructuralModel::Planar;
        let (method_en, method_de) = match method {
            AnalysisMethodChoice::Lf => ("The lateral force method is declared, which is not allowed here.", "Angegeben ist das Ersatzkraftverfahren, das hier nicht zulässig ist."),
            AnalysisMethodChoice::Mrs => ("Modal response spectrum analysis is declared, and the program computes the forces with it.", "Angegeben ist die Modalanalyse, und das Programm berechnet die Kräfte mit ihr."),
            AnalysisMethodChoice::Pushover | AnalysisMethodChoice::Nlth => ("A nonlinear analysis is declared; the forces here still come from the lateral force method.", "Angegeben ist eine nichtlineare Berechnung; die Kräfte hier stammen weiterhin aus dem Ersatzkraftverfahren."),
            AnalysisMethodChoice::Derived => ("No method is declared; the forces here come from the lateral force method.", "Es ist kein Verfahren angegeben; die Kräfte hier stammen aus dem Ersatzkraftverfahren."),
        };
        let (model_en, model_de) = match model {
            StructuralModel::Planar => ("Two planar models are declared, which are not allowed here.", "Angegeben sind zwei ebene Modelle, die hier nicht zulässig sind."),
            StructuralModel::Spatial => ("A spatial model is declared; the program itself computes with a planar one and cannot check it.", "Angegeben ist ein räumliches Modell; das Programm selbst rechnet mit einem ebenen und kann es nicht prüfen."),
            StructuralModel::Unstated => ("No model is declared.", "Es ist kein Modell angegeben."),
        };
        let (en, de) = match (building.plan_regular, building.elevation_regular) {
            (true, true) => ("Declared regular"""),
('allowed, but a spatial model is required. The document has no entry for the model, so its use is not verified.".to_string()','allowed, but a spatial model is required. {MODEL}")'),
('zulässig, verlangt aber ein räumliches Modell. Das Dokument hat keine Angabe zum Modell, seine Verwendung ist nicht nachgewiesen.".to_string()','zulässig, verlangt aber ein räumliches Modell. {MODEL}")'),
(' the registry holds this factor as unverified, and the forces come from the lateral force method, because the document has no entry for the method.", if',' the registry holds this factor as unverified. {method_en}{}", if'),
(' dieser Faktor steht im Register als ungeprüft, und die Kräfte stammen aus dem Ersatzkraftverfahren, weil das Dokument keine Angabe zum Verfahren hat.", if',' dieser Faktor steht im Register als ungeprüft. {method_de}{}", if'),
('if plan { "" } else { " on a spatial model" }),','if plan { "" } else { " on a spatial model" }, if plan { String::new() } else { format!(" {model_en}") }),'),
('if plan { "" } else { " am räumlichen Modell" }),','if plan { "" } else { " am räumlichen Modell" }, if plan { String::new() } else { format!(" {model_de}") }),'),
("""        let judged = if regular { base.status(semio_s_plugin_norm_compliance::CheckStatus::Pass) } else { base.evidence_only(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis) };
        judged.explanation(lc(&en, &de)).ndps(&q_ndps).build()
""","""        let mut judged = if regular {
            base.status(semio_s_plugin_norm_compliance::CheckStatus::Pass)
        } else if method_fault || model_fault {
            base.status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        } else {
            base.evidence_only(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis)
        };
        if !building.elevation_regular && matches!(method, AnalysisMethodChoice::Lf | AnalysisMethodChoice::Derived) {
            judged = judged.remedy(analysis_method_remedy(bid, bpath));
        }
        if !building.plan_regular && model != StructuralModel::Spatial {
            judged = judged.remedy(structural_model_remedy(bid, bpath));
        }
        judged.explanation(lc(&en, &de)).ndps(&q_ndps).build()
"""),
('use semio_s_plugin_norm_compliance::record_ndp_reads;\n','use semio_s_artifact_norm_en1998_model::{AnalysisMethodChoice, StructuralModel};\nuse semio_s_plugin_norm_compliance::record_ndp_reads;\n'),
('    .status(if lfm_ok { semio_s_plugin_norm_compliance::CheckStatus::Pass } else { semio_s_plugin_norm_compliance::CheckStatus::Warning })\n    .annex(annex)\n    .explanation(lc(\n        &format!("T1={t1:.3}s (method','    .status(match (lfm_ok, building.analysis_method) {\n        (true, _) => semio_s_plugin_norm_compliance::CheckStatus::Pass,\n        (false, AnalysisMethodChoice::Lf) => semio_s_plugin_norm_compliance::CheckStatus::Fail,\n        (false, _) => semio_s_plugin_norm_compliance::CheckStatus::Warning,\n    })\n    .annex(annex)\n    .explanation(lc(\n        &format!("T1={t1:.3}s (method'),
("""    if !lfm_ok {
        let subject""","""    if building.analysis_method == AnalysisMethodChoice::Mrs {
        lfm = lfm.not_applicable(lc("The building declares a modal response spectrum analysis: the lateral force method is not used.", "Das Gebäude gibt eine Modalanalyse an: das Ersatzkraftverfahren wird nicht verwendet."));
    } else if !lfm_ok {
        lfm = lfm.remedy(analysis_method_remedy(bid, bpath));
        let subject"""),
)
t=open(S+BR,encoding='utf-8').read()
for w,v in(('a spatial model is required. {MODEL}")','a spatial model is required. {model_en}")'),('verlangt aber ein räumliches Modell. {MODEL}")','verlangt aber ein räumliches Modell. {model_de}")')):
    i=t.index(w); j=t.rindex('"',0,i); t=t[:j]+'format!('+t[j:]; t=t.replace(w,v)
open(S+BR,'w',encoding='utf-8').write(t)
ST='🧬️schema/💡️inferences/🌍️full-seismic-check/🧱️system-checks/🏬️storey-forces-and-drift/🦀️.rs'
SPATIAL='''        let spatial = (!building.plan_regular || delta > limit + 1e-12) && building.structural_model == semio_s_artifact_norm_en1998_model::StructuralModel::Spatial;
        if spatial {
            tor = tor.evidence_only(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis).explanation(lc(
                &format!("The simplified torsion procedure does not apply (planRegular={}, bound {limit:.2}), and the building declares a spatial model. The document holds no torsional effects of that model; the forces here are still amplified by δ = {delta:.3}.", building.plan_regular),
                &format!("Das vereinfachte Torsionsverfahren gilt nicht (planRegular={}, Grenze {limit:.2}), und das Gebäude gibt ein räumliches Modell an. Das Dokument enthält keine Torsionswirkungen dieses Modells; die Kräfte hier sind weiterhin mit δ = {delta:.3} vergrössert.", building.plan_regular),
            ));
        } else if delta > limit + 1e-12 {
'''

ed(ST,('        if delta > limit + 1e-12 {\n',SPATIAL),
('herstellen oder räumliches Modell mit Torsionsmomenten verwenden."),\n            ));\n        } else {\n','herstellen oder räumliches Modell mit Torsionsmomenten verwenden."),\n            )).remedy(structural_model_remedy(bid, bpath));\n        } else {\n'))

HELP=sys.argv[2]
q=open(S+HELP,encoding='utf-8').read(); open(S+HELP,'w',encoding='utf-8').write(q.rstrip('\n')+'\n\n'+"""/// 🧭 The remedy that declares a method allowed for a building irregular in elevation or with a long period.
pub fn analysis_method_remedy(bid: &str, bpath: &str) -> Remedy {
    Remedy::one_of(SubjectRef::new(bid, format!("{bpath}.analysisMethod"), lc("Analysis method", "Berechnungsverfahren")), vec!["mrs".into(), "pushover".into(), "nlth".into()], lc("Use and declare a modal response spectrum analysis or a nonlinear analysis.", "Modalanalyse oder nichtlineare Berechnung verwenden und angeben."))
}

/// 🧊 The remedy that declares the spatial model a building irregular in plan needs.
pub fn structural_model_remedy(bid: &str, bpath: &str) -> Remedy {
    Remedy::one_of(SubjectRef::new(bid, format!("{bpath}.structuralModel"), lc("Structural model", "Tragwerksmodell")), vec!["spatial".into()], lc("Use and declare a spatial model.", "Räumliches Modell verwenden und angeben."))
}\n""")
ed(BR,('        let tor_ok = building.plan_regular;\n','        let tor_ok = building.plan_regular || building.structural_model == StructuralModel::Spatial;\n'),
('Grundrissregelmässigkeit für Torsion bei Mehrfachsystemen herstellen (§4.2.3.1)."),\n            ));\n','Grundrissregelmässigkeit für Torsion bei Mehrfachsystemen herstellen (§4.2.3.1)."),\n            )).remedy(structural_model_remedy(bid, bpath));\n'),
('mehrere Aussteifungssysteme={claimed}, Rahmen={has_frame}, Wand={has_wall}, Grundrissregelmässigkeit={}", building.plan_regular)','mehrere Aussteifungssysteme={claimed}, Rahmen={has_frame}, Wand={has_wall}, Grundrissregelmässigkeit={}, Tragwerksmodell={}", building.plan_regular, building.structural_model.token())'),
('multipleResistingSystems={claimed}, frame={has_frame}, wall={has_wall}, planRegular={}", building.plan_regular)','multipleResistingSystems={claimed}, frame={has_frame}, wall={has_wall}, planRegular={}, structuralModel={}", building.plan_regular, building.structural_model.token())'))

ed(ST,('oder räumliches Modell mit Torsionsmomenten verwenden."),\n            ));\n        } else if !building.plan_regular','oder räumliches Modell mit Torsionsmomenten verwenden."),\n            )).remedy(structural_model_remedy(bid, bpath));\n        } else if !building.plan_regular'))
O='🔮️oracles/'
ed(O+'🌍️site-and-structures/🐍️.py',
('        row(out, f"en1998.1.{bid}.regularity.claim", 0.0, "pass" if b["planRegular"] and b["elevationRegular"] else "unverifiedBasis")\n',
"""        banned = (not b["elevationRegular"] and b["analysisMethod"] == "lf") or (not b["planRegular"] and b["structuralModel"] == "planar")
        row(out, f"en1998.1.{bid}.regularity.claim", 1.0 if banned else 0.0, "fail" if banned else "pass" if b["planRegular"] and b["elevationRegular"] else "unverifiedBasis")
"""),
('        row(out, f"en1998.3.{a[\'id\']}.analysisMethod", 0.0, "pass" if ok else "warning")\n',
"""        row(out, f"en1998.3.{a['id']}.analysisMethod", 0.0, "pass" if ok else "warning")
        retrofit = a["retrofitChordRotationYieldRad" if limit_state == "dl" else "retrofitChordRotationUltimateRad"]
        demand = abs(a["chordRotationDemandRad"])
        if demand > 0 and retrofit > 0 and a["retrofitCapacitySource"].strip():
            util = ratio(demand, retrofit / (cf * a["gammaEl"]) * (0.75 if limit_state == "sd" else 1.0))
            row(out, f"en1998.3.{a['id']}.chordRotation", util, verdict(util, True), demand)
"""))
ed(O+'🚦️check-outcome/🐍️.py',
('and not (has_frame and has_wall and b["planRegular"]):','and not (has_frame and has_wall and (b["planRegular"] or b["structuralModel"] == "spatial")):'),
('        rows.append({"id": f"en1998.1.{bid}.lfm", "utilization": 0.0, "status": "unverifiedBasis" if','        method = b["analysisMethod"]\n        rows.append({"id": f"en1998.1.{bid}.lfm", "utilization": 1.0, "status": "fail"} if method == "lf" and not applicable else {"id": f"en1998.1.{bid}.lfm", "utilization": 0.0, "status": "notApplicable" if method == "mrs" else "unverifiedBasis" if'),
("""                delta = 1 + 0.6 * (0.5 * across + e0) / max(across, 1e-9)
                out(f"en1998.1.{bid}.{sid}.torsion", delta / 1.6, ["ndp.en1998.en.torsion.simplified-bound"])
""","""                delta = 1 + 0.6 * (0.5 * across + e0) / max(across, 1e-9)
                simplified = b["planRegular"] and delta <= 1.6 + 1e-12
                if simplified:
                    out(f"en1998.1.{bid}.{sid}.torsion", delta / 1.6, ["ndp.en1998.en.torsion.simplified-bound"])
                else:
                    spatial = b["structuralModel"] == "spatial"
                    rows.append({"id": f"en1998.1.{bid}.{sid}.torsion", "utilization": 0.0 if spatial else max(delta / 1.6, 1.0), "status": "unverifiedBasis" if spatial else "fail"})
"""))
ed(O+'🕳️missing-inputs/🐍️.py',('        capacities = [a["chordRotationYieldRad"], a["chordRotationUltimateRad"]]\n','        capacities = [a[k] for k in ("chordRotationYieldRad", "chordRotationUltimateRad", "retrofitChordRotationYieldRad", "retrofitChordRotationUltimateRad")]\n'))
import json,os
FX='🧪️tests/🧫️fixtures/🚦️check-outcome/'
d=json.load(open(S+FX+'families-pass/🔣️.json',encoding='utf-8'))
for b,(plan,elevation,method,model) in zip(d['buildings'],[(True,False,'mrs','unstated'),(False,True,'derived','spatial'),(True,False,'lf','unstated'),(False,True,'derived','planar')]):
    b['planRegular'],b['elevationRegular'],b['analysisMethod'],b['structuralModel']=plan,elevation,method,model
a={x['id']:x for x in d['assessments']}
a['as-1'].update(chordRotationDemandRad=0.02,retrofitChordRotationUltimateRad=0.03,retrofitCapacitySource='Test report 17/2026')
a['as-2'].update(chordRotationDemandRad=0.06,retrofitChordRotationUltimateRad=0.09,retrofitCapacitySource='Test report 18/2026')
os.makedirs(S+FX+'seismic-declared-methods',exist_ok=True)
open(S+FX+'seismic-declared-methods/🔣️.json','w',encoding='utf-8').write(json.dumps(d,ensure_ascii=False,indent=2)+'\n')
rows=[('1.bldg-office.regularity.claim','unverifiedBasis','0'),('1.bldg-office.lfm','notApplicable','0'),('1.bldg-steel-hall.regularity.claim','unverifiedBasis','0'),('1.bldg-steel-hall.sys-x.torsion','unverifiedBasis','0'),
('1.bldg-masonry-house.regularity.claim','fail','1'),('1.bldg-masonry-house.lfm','fail','1'),('1.bldg-timber-hall.regularity.claim','fail','1'),('1.bldg-timber-hall.sys-x.torsion','fail','1'),
('3.as-1.chordRotation','fail','1.0666666667'),('3.as-2.chordRotation','unverifiedBasis','0.6666666667')]
F='🧪️tests/🚦️check-outcome-en1998-1/🥒️.feature'
t=open(S+F,encoding='utf-8').read()
open(S+F,'w',encoding='utf-8').write(t.rstrip('\n')+'\n'+''.join(f'      | declared-{i:02} | shared://🚦️check-outcome/seismic-declared-methods/🔣️.json | en1998.{k} | {s} | {u} | 1e-6 |\n' for i,(k,s,u) in enumerate(rows,1)))
TESTS='''#[semio_framework_async_macros::async_test]
async fn a_declared_method_or_model_the_irregularity_excludes_fails_and_an_allowed_one_stays_open() {
    use semio_s_artifact_norm_en1998_model::{AnalysisMethodChoice, StructuralModel};
    let mut document = En1998Snapshot::compliant_de_office();
    let id = document.buildings[0].id.clone();
    let mut row_of = |plan: bool, elevation: bool, method: AnalysisMethodChoice, model: StructuralModel, row: &str| {
        let building = &mut document.buildings[0];
        (building.plan_regular, building.elevation_regular, building.analysis_method, building.structural_model) = (plan, elevation, method, model);
        find(&inferences::evaluate(&document), &format!("{id}.{row}")).clone()
    };
    for (plan, elevation, method, model, status, field) in [
        (true, false, AnalysisMethodChoice::Lf, StructuralModel::Unstated, CheckStatus::Fail, Some(".analysisMethod")),
        (true, false, AnalysisMethodChoice::Mrs, StructuralModel::Planar, CheckStatus::UnverifiedBasis, None),
        (false, true, AnalysisMethodChoice::Lf, StructuralModel::Planar, CheckStatus::Fail, Some(".structuralModel")),
        (false, true, AnalysisMethodChoice::Lf, StructuralModel::Spatial, CheckStatus::UnverifiedBasis, None),
        (true, true, AnalysisMethodChoice::Lf, StructuralModel::Planar, CheckStatus::Pass, None),
    ] {
        let claim = row_of(plan, elevation, method, model, "regularity.claim");
        assert_eq!(claim.status, status, "{}", claim.explanation.en);
        assert_eq!(claim.remedies.first().map(|remedy| remedy.target.path.rsplit_once('.').expect("field").1.to_owned()), field.map(|field| field[1..].to_owned()));
    }
    assert_eq!(row_of(true, false, AnalysisMethodChoice::Lf, StructuralModel::Unstated, "lfm").status, CheckStatus::Fail);
    assert_eq!(row_of(true, false, AnalysisMethodChoice::Derived, StructuralModel::Unstated, "lfm").status, CheckStatus::Warning);
    assert_eq!(row_of(true, false, AnalysisMethodChoice::Mrs, StructuralModel::Unstated, "lfm").status, CheckStatus::NotApplicable);
    assert_eq!(row_of(false, true, AnalysisMethodChoice::Derived, StructuralModel::Unstated, "sys-x.torsion").status, CheckStatus::Fail);
    assert_eq!(row_of(false, true, AnalysisMethodChoice::Derived, StructuralModel::Spatial, "sys-x.torsion").status, CheckStatus::UnverifiedBasis);
}

#[semio_framework_async_macros::async_test]
async fn a_capacity_after_a_retrofit_counts_only_with_its_source_and_is_never_verified() {
    let mut document = En1998Snapshot::full_showcase();
    let row = document.assessments.iter().position(|a| a.id == "as-2").expect("as-2");
    let mut check_of = |demand: f64, retrofit: f64, source: &str| {
        let a = &mut document.assessments[row];
        (a.chord_rotation_demand_rad, a.retrofit_chord_rotation_ultimate_rad, a.retrofit_capacity_source) = (demand, retrofit, source.into());
        find(&inferences::evaluate(&document), "as-2.chordRotation").clone()
    };
    let targets = |check: &semio_s_plugin_norm_compliance::CheckResult, field: &str| check.remedies.iter().any(|remedy| remedy.target.path.ends_with(field));
    let without = check_of(0.06, 0.0, "");
    assert!(without.status == CheckStatus::Fail && targets(&without, ".retrofitChordRotationUltimateRad"), "{}", without.explanation.en);
    let unsourced = check_of(0.06, 0.09, "  ");
    assert!(unsourced.status == CheckStatus::Fail && targets(&unsourced, ".retrofitCapacitySource"), "{}", unsourced.explanation.en);
    assert!((unsourced.utilization - without.utilization).abs() < 1.0e-12);
    let sourced = check_of(0.06, 0.09, "Test report 18/2026");
    assert_eq!(sourced.status, CheckStatus::UnverifiedBasis, "{}", sourced.explanation.en);
    assert!((sourced.utilization - 0.06 / 0.09).abs() < 1.0e-12);
    assert!(sourced.explanation.en.contains("Test report 18/2026") && sourced.explanation.de.contains("Test report 18/2026"));
    let weak = check_of(0.06, 0.05, "Test report 18/2026");
    assert!(weak.status == CheckStatus::Fail && targets(&weak, ".retrofitChordRotationUltimateRad"), "{}", weak.explanation.en);
}

'''
ed('🧬️schema/🧪️tests/⚖️compliance/🦀️.rs',('#[semio_framework_async_macros::async_test]\nasync fn compliant_example_evaluates_clean() {',TESTS+'#[semio_framework_async_macros::async_test]\nasync fn compliant_example_evaluates_clean() {'))
