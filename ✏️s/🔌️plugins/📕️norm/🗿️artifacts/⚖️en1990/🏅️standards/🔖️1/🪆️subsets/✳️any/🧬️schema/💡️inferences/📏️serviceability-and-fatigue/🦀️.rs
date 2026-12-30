//! 📏️ Serviceability and fatigue checks of the EN 1990 compliance report: the SLS combinations against C_d (Eq. 6.13), Annex A1.4 deflection and vibration, and the fatigue action range. See [`super`].

use super::*;

//#region 🔖️ComplianceReport
pub(super) fn push_sls_action_effects(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]) {
    let stated = [member.sls_limit_char, member.sls_limit_freq, member.sls_limit_qp].iter().any(|limit| *limit > 0.0);
    for (equation, field, limit) in [(Equation::Characteristic, "slsLimitChar", member.sls_limit_char), (Equation::Frequent, "slsLimitFreq", member.sls_limit_freq), (Equation::QuasiPermanent, "slsLimitQp", member.sls_limit_qp)] {
        let id = format!("en1990.sls.{}.{}", member.id, equation.label());
        let clause = ClauseId::new("EN 1990", "§6.5.3", equation.label());
        let title = equation.title();
        let subject = member_subject(member, field);
        if limit <= 0.0 && stated {
            report.push(missing_input(id, "EN 1990 SLS", clause, copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, vec![(subject, copy("Enter the serviceability criterion C_d of this combination.", "Das Gebrauchstauglichkeitskriterium C_d dieser Kombination eintragen."))], copy("Another combination of the member has a criterion C_d, this one has 0. The 0 can be meant or forgotten, so the combination is not verified.", "Eine andere Kombination des Bauteils hat ein Kriterium C_d, diese hat 0. Die 0 kann gemeint oder vergessen sein, deshalb ist die Kombination nicht nachgewiesen.")));
            continue;
        }
        if limit <= 0.0 {
            report.push(not_applicable(id, "EN 1990 SLS", clause, subject, copy(title.0, title.1), document.annex, copy("No serviceability criterion C_d defined for this combination.", "Kein Gebrauchstauglichkeitskriterium C_d für diese Kombination definiert.")));
            continue;
        }
        for direction in DIRECTIONS {
            let Some(ctx) = context_for(document, FactorSet::StrB) else { return };
            let Some(combination) = extreme(&ctx, actions, equation, direction) else { continue };
            let total = combination.total();
            report.push(
                ResistanceCheck {
                    id: directed_id(id.clone(), direction),
                    part: "EN 1990 SLS".into(),
                    clause: clause.clone(),
                    subject: subject.clone(),
                    title: directed_title(title.0, title.1, direction),
                    annex: document.annex,
                    effect: direction * total,
                    resistance: limit,
                    explanation: copy(format!("E_d = {total:.1} N ({}), |E_d| ≤ C_d = {limit:.1} N (Eq. 6.13)", combination.describe()), format!("E_d = {} N ({}), |E_d| ≤ C_d = {} N (Gl. 6.13)", semio_s_plugin_norm_compliance::german_number(format_args!("{total:.1}")), combination.describe_de(), semio_s_plugin_norm_compliance::german_number(format_args!("{limit:.1}")))),
                    remedy_en: &format!("Raise the criterion C_d of {} ({})", member.label_en, equation.label()),
                    remedy_de: &format!("Kriterium C_d von {} ({}) erhöhen", member.label_de, equation.label()),
                    open: open_in(open, None),
                }
                .build_citing(&psi_ndps(document)),
            );
        }
    }
}

const SLS_STATIONS: usize = 10;

/// 📐️ Elastic line of a simply supported prismatic member under uniform load, `w(s) = 16/5 · (s − 2s³ + s⁴)` normalised to a unit peak at midspan (EN 1990 Annex A1.4, Fig. A1.1); the stations of the deflection checks follow it.
fn elastic_line(s: f64) -> f64 {
    3.2 * s * (1.0 - 2.0 * s * s + s * s * s)
}

fn deflection_check(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, key: &str, field: &str, value: f64, ratio: f64, title: (&str, &str), relief: Option<LocalizedCopy>, remedy: Option<Remedy>) {
    let clause = ClauseId::new("EN 1990", "A1.4.2", "A1.4.2");
    let id = format!("en1990.a14.{key}.{}", member.id);
    let subject = member_subject(member, field);
    if ratio > 0.0 && member.span <= 0.0 {
        let (status, explanation) = if value == 0.0 {
            (CheckStatus::UnverifiedBasis, copy(format!("A limit L/{ratio:.0} is entered, but the span is missing. The check is not carried out."), format!("Eine Grenze L/{ratio:.0} ist eingetragen, die Stützweite fehlt aber. Der Nachweis wird nicht geführt.")))
        } else {
            (CheckStatus::Fail, copy(format!("The deflection of {:.1} mm cannot be verified against L/{ratio:.0}, because the span is missing.", value * 1000.0), format!("Die Durchbiegung von {} mm kann nicht gegen L/{ratio:.0} nachgewiesen werden, weil die Stützweite fehlt.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", value * 1000.0)))))
        };
        report.push(missing_input(id, "EN 1990 Annex A1.4", clause, copy(title.0, title.1), document.annex, status, vec![(member_subject(member, "span"), copy("Enter the span of the member.", "Die Stützweite des Bauteils eintragen."))], explanation));
        return;
    }
    if ratio <= 0.0 && value != 0.0 {
        let limit_field = if key == "deflection-w3" { "deflectionLimitRatioW3" } else { "deflectionLimitRatio" };
        report.push(missing_input(id, "EN 1990 Annex A1.4", clause, copy(title.0, title.1), document.annex, CheckStatus::UnverifiedBasis, vec![(member_subject(member, limit_field), copy("Enter the deflection limit L/n.", "Die Durchbiegungsgrenze L/n eintragen."))], copy(format!("The deflection of {:.1} mm is not verified, because no limit L/n is entered.", value * 1000.0), format!("Die Durchbiegung von {} mm ist nicht nachgewiesen, weil keine Grenze L/n eingetragen ist.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", value * 1000.0))))));
        return;
    }
    if ratio <= 0.0 {
        report.push(not_applicable(id, "EN 1990 Annex A1.4", clause, subject, copy(title.0, title.1), document.annex, copy("No deflection limit L/n defined.", "Keine Durchbiegungsgrenze L/n definiert.")));
        return;
    }
    let limit = member.span / ratio;
    let parts = [("deflectionW1", member.deflection_w1), ("deflectionW3", member.deflection_w3)];
    let open: Vec<&str> = parts.iter().filter(|(name, part)| *part == 0.0 && (key == "deflection" || *name == field) && within_limit(value.abs() / limit)).map(|(name, _)| *name).collect();
    let text = copy(
        format!("{:.1} mm vs L/{ratio:.0} = {:.1} mm (L = {:.2} m).", value * 1000.0, limit * 1000.0, member.span),
        format!("{} mm gegenüber L/{ratio:.0} = {} mm (L = {} m).", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", value * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit * 1000.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.span))));
    let text = relief.map_or(text.clone(), |note| copy(format!("{} {}", text.en, note.en), format!("{} {}", text.de, note.de)));
    let mut builder = CheckResult::assess(id, "EN 1990 Annex A1.4", clause, subject.clone(), copy(title.0, title.1)).ndp("ndp.en1990.e90-24.1").utilization(q_len(value.abs()), q_len(limit)).annex(document.annex).explanation(if open.is_empty() { text } else { name_open_entries(&open, text) })
    .sampled(SLS_STATIONS, |s| {
        let w = value.abs() * elastic_line(s);
        (w / limit, vec![q_len(w), q_len(limit)])
    });
    if value.abs() > limit {
        builder = builder.remedy(remedy.unwrap_or_else(|| {
            within_magnitude(subject, QuantityKind::Length, value, limit, copy(format!("Reduce the deflection of {} to at most {:.1} mm.", member.label_en, limit * 1000.0), format!("Durchbiegung von {} auf höchstens {} mm reduzieren.", member.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", limit * 1000.0)))))
        }));
    }
    if !open.is_empty() {
        builder = leave_open(builder, open.iter().map(|name| (member_subject(member, name), copy("Enter this part of the deflection.", "Diesen Anteil der Durchbiegung eintragen."))));
    }
    report.push(builder.build());
}

/// 📉️ The net deflection the check of a member compares with its limit (see [`governing_net_deflection`]).
pub fn net_deflection(member: &Member) -> f64 {
    governing_net_deflection(member.deflection_w1 + member.deflection_w2 - member.precamber, member.deflection_w3)
}

pub(super) fn push_sls_deflection(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let net = net_deflection(member);
    let total = net + member.precamber;
    let relief = (net != member.deflection_w1 + member.deflection_w2 - member.precamber + member.deflection_w3).then(|| copy("The state before the variable load governs: w3 acts against the lasting deflection or camber and is not counted, because it is not always there.", "Der Zustand vor der veränderlichen Last ist maßgebend: w3 wirkt der ständigen Durchbiegung oder Überhöhung entgegen und wird nicht angesetzt, weil er nicht immer vorhanden ist."));
    let limit = if member.deflection_limit_ratio > 0.0 { member.span / member.deflection_limit_ratio } else { 0.0 };
    let subject = member_subject(member, "precamber");
    let camber = if net < 0.0 {
        let most = total + limit;
        Remedy::at_most(subject, q_len(member.precamber), q_len(most), copy(format!("Pre-camber {} by at most {:.1} mm.", member.label_en, most * 1000.0), format!("{} um höchstens {} mm überhöhen.", member.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", most * 1000.0)))))
    } else {
        let least = total - limit;
        Remedy::at_least(subject, q_len(member.precamber), q_len(least), copy(format!("Pre-camber {} by at least {:.1} mm.", member.label_en, least * 1000.0), format!("{} um mindestens {} mm überhöhen.", member.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", least * 1000.0)))))
    };
    deflection_check(report, document, member, "deflection", "deflectionW3", net, member.deflection_limit_ratio, ("Net deflection w_net,fin = w1 + w2 + w3 − w_c", "Enddurchbiegung w_net,fin = w1 + w2 + w3 − w_c"), relief, Some(camber));
    deflection_check(report, document, member, "deflection-w3", "deflectionW3", member.deflection_w3, member.deflection_limit_ratio_w3, ("Variable-action deflection w3", "Durchbiegung aus veränderlicher Einwirkung w3"), None, None);
}

pub(super) fn push_sls_vibration(report: &mut CheckReport, document: &En1990Snapshot, member: &Member) {
    let id = format!("en1990.a14.vibration.{}", member.id);
    let clause = ClauseId::new("EN 1990", "A1.4.4", "A1.4.4");
    let subject = member_subject(member, "vibrationFrequency");
    if member.vibration_frequency_min <= 0.0 && member.vibration_frequency != 0.0 {
        report.push(missing_input(id, "EN 1990 Annex A1.4", clause, copy("Vibration frequency", "Schwingungsfrequenz"), document.annex, CheckStatus::UnverifiedBasis, vec![(member_subject(member, "vibrationFrequencyMin"), copy("Enter the minimum frequency.", "Die Mindestfrequenz eintragen."))], copy(format!("The frequency of {:.2} Hz is not verified, because no minimum frequency is entered.", member.vibration_frequency), format!("Die Frequenz von {} Hz ist nicht nachgewiesen, weil keine Mindestfrequenz eingetragen ist.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.vibration_frequency))))));
        return;
    }
    if member.vibration_frequency_min <= 0.0 {
        report.push(not_applicable(id, "EN 1990 Annex A1.4", clause, subject, copy("Vibration frequency", "Schwingungsfrequenz"), document.annex, copy("No vibration frequency criterion defined.", "Kein Schwingungsfrequenzkriterium definiert.")));
        return;
    }
    let mut builder = CheckResult::assess(id, "EN 1990 Annex A1.4", clause, subject.clone(), copy("Vibration frequency", "Schwingungsfrequenz"))
        .minimum(q_dim(member.vibration_frequency), q_dim(member.vibration_frequency_min))
        .ndp("ndp.en1990.e90-24.2")
        .annex(document.annex)
        .explanation(copy(format!("f = {:.2} Hz vs f_min = {:.2} Hz", member.vibration_frequency, member.vibration_frequency_min), format!("f = {} Hz gegenüber f_min = {} Hz", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.vibration_frequency)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.vibration_frequency_min)))));
    if member.vibration_frequency < member.vibration_frequency_min {
        builder = builder.remedy(Remedy::at_least(
            subject,
            q_dim(member.vibration_frequency),
            q_dim(member.vibration_frequency_min),
            copy(format!("Increase natural frequency of {} from {:.2} Hz to at least {:.2} Hz.", member.label_en, member.vibration_frequency, member.vibration_frequency_min), format!("Eigenfrequenz von {} von {} Hz auf mindestens {} Hz erhöhen.", member.label_de, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.vibration_frequency)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", member.vibration_frequency_min)))),
        ));
    }
    report.push(builder.build());
}

/// 📳️ The range of the frequent combination against R_d,FAT: beyond it the check fails, unless the damage sum of a spectrum verifies the member ([`damage_verifies`]); then it warns.
pub(super) fn push_fat(report: &mut CheckReport, document: &En1990Snapshot, member: &Member, actions: &[Action], open: &[OpenAction]) {
    let id = format!("en1990.fat.{}", member.id);
    let clause = ClauseId::new("EN 1990", "§6.4.5", "6.4.5");
    let subject = member_subject(member, "rdFat");
    let title = copy("Fatigue limit state: range of the frequent combination", "Ermüdungsgrenzzustand: Schwingbreite der häufigen Kombination");
    let ctx = context_for(document, FactorSet::StrB).filter(|_| member.rd_fat > 0.0);
    let bound = |direction: f64| ctx.as_ref().and_then(|ctx| governing_dir(ctx, actions, Equation::Frequent, direction).ok()).and_then(|(worst, _)| worst).map(|combination| combination.total());
    let (Some(upper), Some(lower)) = (bound(1.0), bound(-1.0)) else {
        report.push(not_applicable(id, "EN 1990 FAT", clause, subject, title, document.annex, copy("No fatigue resistance R_d,FAT is entered for this member.", "Für dieses Bauteil ist kein Ermüdungswiderstand R_d,FAT eingetragen.")));
        return;
    };
    let range = upper - lower;
    let mut check =
        ResistanceCheck {
            id,
            part: "EN 1990 FAT".into(),
            clause,
            subject,
            title,
            annex: document.annex,
            effect: range,
            resistance: member.rd_fat,
            explanation: copy(format!("Range of the frequent combination ΔE = {upper:.1} − ({lower:.1}) = {range:.1} N vs R_d,FAT = {:.1} N (detailed damage: E90.21)", member.rd_fat), format!("Schwingbreite der häufigen Kombination ΔE = {} − ({}) = {} N gegenüber R_d,FAT = {} N (Schädigung: E90.21)", semio_s_plugin_norm_compliance::german_number(format_args!("{upper:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lower:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{range:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", member.rd_fat)))),
            remedy_en: "Increase R_d,FAT",
            remedy_de: "R_d,FAT erhöhen",
            open: open.iter().filter(|action| action.class == ActionClass::Variable).collect(),
        }
        .builder(&[]);
    if !within_limit(range / member.rd_fat) && damage_verifies(document, member) {
        check = check.status(CheckStatus::Warning);
    }
    report.push(check.build());
}
//#endregion 🔖️ComplianceReport
