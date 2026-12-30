//! 🏗️ Ultimate limit state checks of the EN 1990 compliance report: STR, GEO sets B and C, EQU, accidental and seismic combinations generated from the member's actions. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
fn describe(combination: &Combination) -> String {
    let text = combination.describe();
    if combination.deviates() { format!("{text} [deviates from NA]") } else { text }
}

fn describe_de(combination: &Combination) -> String {
    let text = combination.describe_de();
    if combination.deviates() { format!("{text} [weicht vom NA ab]") } else { text }
}

fn ultimate_equations(annex: AnnexChoice, domain: Domain) -> &'static [Equation] {
    if offers_610ab(annex, domain) { &[Equation::E610a, Equation::E610b] } else { &[Equation::E610] }
}

/// ⚖️ Which fundamental equation the check uses and how it compares with the material norms, which always use Eq. 6.10. Eq. 6.10 is never smaller than 6.10a or 6.10b, because ψ0 and ξ do not exceed 1.
fn equation_basis(document: &En1990Snapshot) -> LocalizedCopy {
    if offers_610ab(document.annex, document.structure_kind.domain()) {
        copy(
            "Equations 6.10a and 6.10b, buildings under the EN annex; the larger effect governs. The material norms use Eq. 6.10, which is on the safe side, so their design effect can be larger.",
            "Gleichungen 6.10a und 6.10b, Gebäude im EN-Anhang; die größere Wirkung ist maßgebend. Die Materialnormen verwenden Gl. 6.10, die auf der sicheren Seite liegt; ihre Bemessungswirkung kann daher größer sein.")
    } else if document.structure_kind.is_bridge() {
        copy("Equation 6.10, the only one for bridges (Annex A2); the material norms use the same.", "Gleichung 6.10, die einzige für Brücken (Anhang A2); die Materialnormen verwenden dieselbe.")
    } else {
        copy("Equation 6.10, because 6.10a and 6.10b are not offered in the NA-DE annex; the material norms use the same.", "Gleichung 6.10, weil 6.10a und 6.10b im NA-DE nicht angeboten werden; die Materialnormen verwenden dieselbe.")
    }
}

pub(super) fn push_uls_str_geo(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]) {
    let basis = equation_basis(document);
    for (kind, field, set, resistance, family) in [("str", "rdStr", FactorSet::StrB, member.rd_str, "STR"), ("geo", "rdGeo", FactorSet::StrB, member.rd_geo, "GEO")] {
        for &equation in ultimate_equations(document.annex, document.structure_kind.domain()) {
            for direction in DIRECTIONS {
                let Some(ctx) = context_for(document, set) else { return };
                let Some(combination) = extreme(&ctx, actions, equation, direction) else { continue };
                let (title, total) = (equation.title(), combination.total());
                let reversed = direction < 0.0;
                report.push(
                    ResistanceCheck {
                        id: directed_id(format!("en1990.{kind}.{}.{}", member.id, equation.label()), direction),
                        part: annex_tag(document, set),
                        clause: ClauseId::new("EN 1990", "§6.4.3.2", equation.label()),
                        subject: member_subject(member, field),
                        title: directed_title(format!("{family} Eq. {} – {}", equation.label(), title.0), format!("{family} Gl. {} – {}", equation.label(), title.1), direction),
                        annex: document.annex,
                        effect: direction * total,
                        resistance,
                        explanation: copy(
                            format!("E_d = {total:.1} N ({}), R_d,{family} = {resistance:.1} N, K_FI = {:.2}. {}", describe(&combination), ctx.k_fi, basis.en),
                            format!("E_d = {} N ({}), R_d,{family} = {} N, K_FI = {}. {}", semio_s_plugin_norm_compliance::german_number(format_args!("{total:.1}")), describe_de(&combination), semio_s_plugin_norm_compliance::german_number(format_args!("{resistance:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", ctx.k_fi)), basis.de)),
                        remedy_en: &format!("Increase R_d,{family} of {}{}", member.label_en, if reversed { " for the reversed effect" } else { "" }),
                        remedy_de: &format!("R_d,{family} von {}{} erhöhen", member.label_de, if reversed { " für die umgekehrte Wirkung" } else { "" }),
                        open: open_in(open, None),
                    }
                    .build_citing(&uls_ndps(document, false)),
                );
            }
        }
    }
}

pub(super) fn push_geo_set_c(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]) {
    for direction in DIRECTIONS {
        let Some(ctx) = context_for(document, FactorSet::GeoC) else { return };
        let Some(combination) = extreme(&ctx, actions, Equation::E610, direction) else { continue };
        let total = combination.total();
        report.push(
            ResistanceCheck {
                id: directed_id(format!("en1990.geo.{}.set-c", member.id), direction),
                part: annex_tag(document, FactorSet::GeoC),
                clause: ClauseId::new("EN 1990", "Table A1.2(C)", "GEO"),
                subject: member_subject(member, "rdGeo"),
                title: directed_title("GEO set C", "GEO Satz C", direction),
                annex: document.annex,
                effect: direction * total,
                resistance: member.rd_geo,
                explanation: copy(format!("GEO set C E_d = {total:.1} N ({}) vs R_d,GEO = {:.1} N", describe(&combination), member.rd_geo), format!("GEO Satz C E_d = {} N ({}) gegenüber R_d,GEO = {} N", semio_s_plugin_norm_compliance::german_number(format_args!("{total:.1}")), describe_de(&combination), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", member.rd_geo)))),
                remedy_en: "Increase R_d,GEO for set C",
                remedy_de: "R_d,GEO für Satz C erhöhen",
                open: open_in(open, None),
            }
            .build_citing(&psi_ndps(document)),
        );
    }
}

/// ⚖️ Equilibrium of the persistent situation (see [`push_equilibrium`]).
pub(super) fn push_uls_equ(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]) {
    push_equilibrium(report, document, member, actions, open, false, [format!("en1990.equ.destab.{}", member.id), format!("en1990.equ.stab.{}", member.id)], ("EQU equilibrium", "EQU Gleichgewicht"));
}

/// ⚖️ The net destabilising effect against R_d,EQU and the destabilising effect against the stabilising capacity, in the main direction and against an effect that lifts what the permanent actions hold down ([`reversed_equilibrium`]); both resistances hold in both senses.
pub(super) fn push_equilibrium(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction], transient: bool, ids: [String; 2], family: (&str, &str)) {
    let part = annex_tag(document, FactorSet::EquA);
    for direction in DIRECTIONS {
        let (governing, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
            let ctx = context_for(document, FactorSet::EquA)?;
            let ctx = if transient { ctx.transient() } else { ctx };
            if direction > 0.0 { governing_dir(&ctx, actions, Equation::E610, direction).ok()?.0 } else { reversed_equilibrium(&ctx, actions).ok()? }
        });
        let Some(combination) = governing else { continue };
        let cited: Vec<&str> = uls_ndps(document, true).into_iter().chain(read).collect();
        let (dst, stb) = (direction * combination.unfavourable, -direction * combination.favourable);
        let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}"));
        report.push(
            ResistanceCheck {
                id: directed_id(ids[0].clone(), direction),
                part: part.clone(),
                clause: ClauseId::new("EN 1990", "Table A1.2(A)", "EQU"),
                subject: member_subject(member, "rdEquDestab"),
                title: directed_title(format!("{}: net destabilising effect", family.0), format!("{}: resultierende destabilisierende Wirkung", family.1), direction),
                annex: document.annex,
                effect: (dst - stb).max(0.0),
                resistance: member.rd_equ_destab,
                explanation: copy(format!("E_d,dst − E_d,stb = {dst:.1} − {stb:.1} N ({}) vs R_d,EQU = {:.1} N", describe(&combination), member.rd_equ_destab), format!("E_d,dst − E_d,stb = {} − {} N ({}) gegenüber R_d,EQU = {} N", german(dst), german(stb), describe_de(&combination), german(member.rd_equ_destab))),
                remedy_en: &format!("Increase R_d,EQU (destabilising) of {}", member.label_en),
                remedy_de: &format!("R_d,EQU (entstabilisierend) von {} erhöhen", member.label_de),
                open: open_in(open, None),
            }
            .build_citing(&cited),
        );
        let capacity = member.rd_equ_stab + stb;
        let mut builder = CheckResult::assess(directed_id(ids[1].clone(), direction), part.clone(), ClauseId::new("EN 1990", "Table A1.2(A)", "EQU-stab"), member_subject(member, "rdEquStab"), directed_title(format!("{}: stabilising capacity", family.0), format!("{}: stabilisierende Kapazität", family.1), direction))
            .utilization(q_force(dst), q_force(capacity))
            .annex(document.annex);
        let text = copy(format!("E_d,dst = {dst:.1} N ({}) vs E_d,stb + R_d = {stb:.1} + {:.1} N", describe(&combination), member.rd_equ_stab), format!("E_d,dst = {} N ({}) gegenüber E_d,stb + R_d = {} + {} N", german(dst), describe_de(&combination), german(stb), german(member.rd_equ_stab)));
        builder = settle_combination(builder, dst, capacity, &open_in(open, None), text);
        if dst > capacity {
            let required = (dst - stb).max(0.0);
            builder = builder.remedy(Remedy::at_least(
                member_subject(member, "rdEquStab"),
                q_force(member.rd_equ_stab),
                q_force(required),
                copy(format!("Increase R_d,EQU (stabilising) of {} to at least {:.1} kN.", member.label_en, required / 1000.0), format!("R_d,EQU (stabilisierend) von {} auf mindestens {} kN erhöhen.", member.label_de, german(required / 1000.0))),
            ));
        }
        report.push(builder.ndps(&cited).build());
    }
}

/// 🛡️ The design resistance one family offers in the accidental or seismic situation: the value entered for the situation, or the persistent one as a named assumption while none is entered.
struct SituationResistance {
    family: &'static str,
    own_field: &'static str,
    field: &'static str,
    value: f64,
    assumed: bool,
}

fn situation_resistances(member: &Member, equation: Equation) -> [SituationResistance; 2] {
    let rows = if equation == Equation::E611b {
        [("STR", "rdStrAccidental", member.rd_str_accidental, "rdStr", member.rd_str), ("GEO", "rdGeoAccidental", member.rd_geo_accidental, "rdGeo", member.rd_geo)]
    } else {
        [("STR", "rdStrSeismic", member.rd_str_seismic, "rdStr", member.rd_str), ("GEO", "rdGeoSeismic", member.rd_geo_seismic, "rdGeo", member.rd_geo)]
    };
    rows.map(|(family, own_field, own, persistent_field, persistent)| {
        let entered = own > 0.0;
        SituationResistance { family, own_field, field: if entered { own_field } else { persistent_field }, value: if entered { own } else { persistent }, assumed: !entered }
    })
}

fn situation_name(equation: Equation) -> LocalizedCopy {
    if equation == Equation::E611b { copy("accidental situation", "außergewöhnliche Situation") } else { copy("seismic situation", "Erdbebensituation") }
}

/// 🕳️ Warns when the accidental or seismic check of a member has no resistance of its own situation and therefore relies on the persistent one.
fn push_assumed_resistances(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, equation: Equation, clause: &ClauseId, resistances: &[SituationResistance]) {
    let assumed: Vec<&SituationResistance> = resistances.iter().filter(|row| row.assumed).collect();
    let Some(first) = assumed.first() else { return };
    let situation = situation_name(equation);
    let listed = assumed.iter().map(|row| format!("R_d,{}", row.family)).collect::<Vec<_>>().join(", ");
    let condition = if equation == Equation::E611b {
        copy("its partial factors for the resistance are not larger than in the persistent situation", "ihre Teilsicherheitsbeiwerte für den Widerstand nicht größer sind als in der ständigen Situation")
    } else {
        copy("its partial factors for the resistance are not larger than in the persistent situation and the resistance does not drop under cyclic loading", "ihre Teilsicherheitsbeiwerte für den Widerstand nicht größer sind als in der ständigen Situation und der Widerstand unter zyklischer Beanspruchung nicht abfällt")
    };
    let mut builder = CheckResult::assess(
        format!("en1990.resistance.assumed.{}.{}", member.id, equation.label()),
        "EN 1990",
        clause.clone(),
        member_subject(member, first.own_field),
        copy(format!("Assumed resistance, {}", situation.en), format!("Angenommener Widerstand, {}", situation.de)),
    )
    .evidence_only(CheckStatus::Warning)
    .annex(document.annex)
    .explanation(copy(
        format!("Nothing is entered for the {} for: {listed}. Eq. {} uses the values of the persistent situation. That is on the safe side only if {}.", situation.en, equation.label(), condition.en),
        format!("Für die {} ist nicht eingetragen: {listed}. Gl. {} verwendet die Werte der ständigen Situation. Das liegt nur dann auf der sicheren Seite, wenn {}.", situation.de, equation.label(), condition.de)));
    for row in assumed {
        builder = builder.remedy(Remedy::advisory(member_subject(member, row.own_field), copy(format!("Enter R_d,{} of {} for the {}.", row.family, member.label_en, situation.en), format!("R_d,{} von {} für die {} eintragen.", row.family, member.label_de, situation.de))));
    }
    report.push(builder.build());
}

fn design_action_check(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction], equation: Equation, absent: (&str, &str)) {
    let id = format!("en1990.{}.{}", equation.label(), member.id);
    let clause = ClauseId::new("EN 1990", if equation == Equation::E611b { "§6.4.3.3" } else { "§6.4.3.4" }, equation.label());
    let title = equation.title();
    let design = if equation == Equation::E611b { ActionClass::Accidental } else { ActionClass::Seismic };
    if !actions.iter().any(|action| action.class == design) {
        report.push(not_applicable(id, "EN 1990", clause, member_subject(member, "rdStr"), copy(title.0, title.1), document.annex, copy(absent.0, absent.1)));
        return;
    }
    let resistances = situation_resistances(member, equation);
    push_assumed_resistances(report, document, member, equation, &clause, &resistances);
    let situation = situation_name(equation);
    for SituationResistance { field, family, value: resistance, assumed, .. } in resistances {
        let origin = if assumed { copy("value of the persistent situation, assumed", "Wert der ständigen Situation, angenommen") } else { copy(format!("entered for the {}", situation.en), format!("eingetragen für die {}", situation.de)) };
        for direction in DIRECTIONS {
            let Some(combination) = context_for(document, FactorSet::StrB).and_then(|ctx| extreme(&ctx, actions, equation, direction)) else { continue };
            let total = combination.total();
            let mut builder = ResistanceCheck {
                id: directed_id(if family == "GEO" { format!("{id}.geo") } else { id.clone() }, direction),
                part: "EN 1990".into(),
                clause: clause.clone(),
                subject: member_subject(member, field),
                title: directed_title(format!("{} – {family}", title.0), format!("{} – {family}", title.1), direction),
                annex: document.annex,
                effect: direction * total,
                resistance,
                explanation: copy(format!("E_d = {total:.1} N ({}) vs R_d,{family} = {resistance:.1} N ({})", describe(&combination), origin.en), format!("E_d = {} N ({}) gegenüber R_d,{family} = {} N ({})", semio_s_plugin_norm_compliance::german_number(format_args!("{total:.1}")), describe_de(&combination), semio_s_plugin_norm_compliance::german_number(format_args!("{resistance:.1}")), origin.de)),
                remedy_en: &format!("Increase R_d,{family} for Eq. {}", equation.label()),
                remedy_de: &format!("R_d,{family} für Gl. {} erhöhen", equation.label()),
                open: open_in(open, Some(design)),
            }
            .builder(&[]);
            if assumed && resistance > 0.0 && within_limit(direction * total / resistance) && open_in(open, Some(design)).is_empty() {
                builder = builder.status(CheckStatus::Warning);
            }
            report.push(builder.build());
        }
    }
}

pub(super) fn push_accidental(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]) {
    design_action_check(report, document, member, actions, open, Equation::E611b, ("No accidental action A_d defined.", "Keine außergewöhnliche Einwirkung A_d definiert."));
}

pub(super) fn push_seismic(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]) {
    design_action_check(report, document, member, actions, open, Equation::E612b, ("No seismic action A_Ed defined.", "Keine seismische Einwirkung A_Ed definiert."));
}

/// 🚦️ The governing STR combination of one member per traffic load group of the `trafficGroups` table: the components of every other group are removed from the generator input, so the group acts alone with the permanent, wind and thermal actions; the effect of larger magnitude counts, whatever its sign; the governing group is reported last (EN 1990 A2.2.2, EN 1991-2 Table 4.4a).
pub(super) fn push_traffic_group_combinations(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action]) {
    if !document.structure_kind.is_bridge() || document.traffic_groups.is_empty() {
        return;
    }
    let Some(ctx) = context_for(document, FactorSet::StrB) else { return };
    let groups: std::collections::BTreeSet<LoadGroup> = document.traffic_groups.iter().filter(|row| document.variables.iter().any(|variable| variable.id == row.variable_id)).map(|row| row.group).collect();
    let mut governing: Option<(LoadGroup, f64)> = None;
    for group in &groups {
        let others: Vec<&str> = document.traffic_groups.iter().filter(|row| row.group != *group).map(|row| row.variable_id.as_str()).collect();
        let kept: Vec<Action> = actions.iter().filter(|action| !others.contains(&action.id.as_str())).cloned().collect();
        let equation = ultimate_equations(document.annex, ctx.domain)[0];
        let Some(combination) = DIRECTIONS.into_iter().filter_map(|direction| extreme(&ctx, &kept, equation, direction)).max_by(|left, right| left.total().abs().total_cmp(&right.total().abs())) else { continue };
        let total = combination.total();
        if governing.map_or(true, |(_, best)| total.abs() > best.abs()) {
            governing = Some((*group, total));
        }
        report.push(
            CheckResult::assess(format!("en1990.a2.traffic-group-combination.{}.{}", group.as_str(), member.id), "EN 1990 Annex A2", ClauseId::new("EN 1990", "A2.2.2", "EN 1991-2 Table 4.4a"), member_subject(member, "rdStr"), copy(format!("Traffic group {} – governing STR combination", group.as_str()), format!("Verkehrslastgruppe {} – maßgebende STR-Kombination", group.as_str())))
                .informative(q_force(total))
                .annex(document.annex)
                .explanation(copy(format!("E_d = {total:.1} N ({}) with {} as the only traffic load group", describe(&combination), group.as_str()), format!("E_d = {} N ({}) mit {} als einziger Verkehrslastgruppe", semio_s_plugin_norm_compliance::german_number(format_args!("{total:.1}")), describe_de(&combination), group.as_str())))
                .ndp_reads()
                .build(),
        );
    }
    if let Some((group, total)) = governing.filter(|_| groups.len() > 1) {
        report.push(
            CheckResult::assess(format!("en1990.a2.traffic-group-governing.{}", member.id), "EN 1990 Annex A2", ClauseId::new("EN 1990", "A2.2.2", "EN 1991-2 Table 4.4a"), member_subject(member, "rdStr"), copy("Governing traffic load group", "Maßgebende Verkehrslastgruppe"))
                .informative(q_force(total))
                .annex(document.annex)
                .explanation(copy(format!("{} governs {} with E_d = {total:.1} N among {} groups", group.as_str(), member.id, groups.len()), format!("{} ist für {} maßgebend mit E_d = {} N unter {} Gruppen", group.as_str(), member.id, semio_s_plugin_norm_compliance::german_number(format_args!("{total:.1}")), groups.len())))
                .build(),
        );
    }
}
//#endregion 🔖️ComplianceReport
