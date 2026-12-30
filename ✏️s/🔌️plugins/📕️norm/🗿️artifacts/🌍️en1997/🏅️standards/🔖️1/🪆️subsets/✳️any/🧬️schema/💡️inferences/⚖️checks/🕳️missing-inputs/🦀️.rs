//! 🕳️ Verifications a document declares but cannot feed: a missing, zero or unusable input is reported on the check itself with the fields to enter, so no demand and no verification disappears without a notice.

use super::*;

/// 🔖️ Prefix of the input checks that no clause verification carries (`en1997.input.<collection>.<id>`).
pub const INPUT: &str = "en1997.input.";

/// 🧷️ One input of a verification: its path in the document, its label and whether the document gives a usable value.
pub struct Need {
    pub path: String,
    pub en: &'static str,
    pub de: &'static str,
    pub given: bool,
}

impl Need {
    /// 🗨️ The label of the input with the id of its row, as a reader sees it.
    pub fn named(&self) -> LocalizedCopy {
        let row = row_words(&self.path);
        loc(&format!("{}{row}", self.en), &format!("{}{row}", self.de))
    }
}

/// 🪪️ The id of the innermost row a document path selects, in brackets behind a label; empty for a path without a row.
pub fn row_words(path: &str) -> String {
    path.rsplit_once("[id=").map_or_else(String::new, |(_, rest)| format!(" ({})", rest.split(']').next().unwrap_or(rest)))
}

/// 🪪️ The document row a verification belongs to.
pub struct Owner<'a> {
    pub collection: &'static str,
    pub id: &'a str,
    pub en: String,
    pub de: String,
    pub annex: AnnexChoice,
}

/// 🏷️ Identity of a reported verification: check id, standard part, clause and title.
pub struct Verification {
    pub id: String,
    pub part: String,
    pub clause: ClauseId,
    pub title: LocalizedCopy,
}

impl Owner<'_> {
    /// 🧷️ An input in a field of this row.
    pub fn need(&self, field: &str, en: &'static str, de: &'static str, given: bool) -> Need {
        Need { path: id_path(self.collection, self.id, field), en, de, given }
    }

    fn subject(&self, path: &str) -> SubjectRef {
        subject_entity(self.id, path, &self.en, &self.de)
    }

    /// 📚️ The outcome `key` of the catalogue entry `entry` for this row.
    pub fn catalogued(&self, entry: &str, key: &str) -> Verification {
        let (part, clause, en, de) = catalogue::entry(entry).map_or(("EN 1997-1", "2.4.3", "Verification", "Nachweis"), |e| (e.part, e.clause, e.en, e.de));
        Verification { id: format!("en1997.{}.{key}.{}", entry.to_ascii_lowercase(), self.id), part: part.into(), clause: ClauseId::new(part, clause.split('.').next().unwrap_or(clause), clause), title: loc(en, de) }
    }

    /// 🧾️ The check of the inputs of this row that no single clause verification carries (EN 1997-1 2.4.3).
    pub fn inputs(&self, en: &str, de: &str) -> Verification {
        Verification { id: format!("{INPUT}{}.{}", self.collection, self.id), part: "EN 1997-1".into(), clause: ClauseId::new("EN 1997-1", "2", "2.4.3"), title: loc(en, de) }
    }

    /// 0️⃣ The verification does not apply because the zero of its input means "none".
    pub fn none(&self, verification: Verification, en: &str, de: &str) -> CheckResult {
        let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
        CheckResult::assess(verification.id, verification.part, verification.clause, self.subject(&format!("{}[id={}]", self.collection, self.id)), verification.title).annex(self.annex).not_applicable(loc(en, de)).build()
    }

    /// 🕳️ The verification with `status` and one remedy per input that is not given; `None` when every input is given.
    pub fn missing(&self, verification: Verification, status: CheckStatus, needs: &[Need]) -> Option<CheckResult> {
        self.unproven(verification, status, needs, loc("Not verified, missing or unusable input", "Nicht nachgewiesen, fehlende oder unbrauchbare Eingabe"))
    }

    /// 0️⃣ The verification stays open because its inputs are 0, which may be meant or forgotten; `None` when every input is given.
    pub fn zero_or_forgotten(&self, verification: Verification, needs: &[Need]) -> Option<CheckResult> {
        self.unproven(verification, CheckStatus::UnverifiedBasis, needs, loc("Not verified, the entry is 0, which may be meant or forgotten", "Nicht nachgewiesen, die Eingabe ist 0, das kann gewollt oder vergessen sein"))
    }

    fn unproven(&self, verification: Verification, status: CheckStatus, needs: &[Need], reason: LocalizedCopy) -> Option<CheckResult> {
        let first = needs.iter().find(|need| !need.given)?;
        let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
        let check = CheckResult::assess(verification.id, verification.part, verification.clause, self.subject(&first.path), verification.title).evidence_only(status).annex(self.annex);
        Some(self.naming(check, needs, reason).build())
    }

    /// 🕳️ Keeps a computed verification open while an input it rests on is 0 or unusable: a kept limit then proves nothing and the row names the fields to enter, an exceeded limit stays a failure.
    pub fn resting_on(&self, check: CheckBuilder, utilization: f64, needs: &[Need]) -> CheckBuilder {
        if !semio_s_plugin_norm_compliance::within_limit(utilization) || needs.iter().all(|need| need.given) {
            return check;
        }
        self.naming(check.status(CheckStatus::UnverifiedBasis), needs, loc("The limit is kept, but it rests on an entry that is 0 or unusable", "Die Grenze ist eingehalten, beruht aber auf einer Eingabe, die 0 oder unbrauchbar ist"))
    }

    pub fn naming(&self, check: CheckBuilder, needs: &[Need], reason: LocalizedCopy) -> CheckBuilder {
        let open: Vec<&Need> = needs.iter().filter(|need| !need.given).collect();
        let list = |text: fn(LocalizedCopy) -> String| open.iter().map(|need| text(need.named())).collect::<Vec<_>>().join(", ");
        let check = check.explanation(loc(&format!("{}: {}.", reason.en, list(|name| name.en)), &format!("{}: {}.", reason.de, list(|name| name.de))));
        open.iter().fold(check, |check, need| check.remedy(Remedy::advisory(self.subject(&need.path), loc(&format!("Enter: {}.", need.en), &format!("Eingeben: {}.", need.de)))))
    }
}

/// 🕳️ States the steps of a comparison whose limit has no source or stands only in this program: a kept limit stays open with the reason (a clause after "because" and "weil"), an exceeded one keeps its failure.
pub fn unsourced(check: CheckBuilder, kept: bool, steps: LocalizedCopy, reason: (&str, &str)) -> CheckBuilder {
    if !kept {
        return check.explanation(steps);
    }
    let open = catalogue::kept_but_open(reason.0, reason.1);
    check.status(CheckStatus::UnverifiedBasis).explanation(loc(&format!("{} {}", steps.en, open.en), &format!("{} {}", steps.de, open.de)))
}

/// ⛰️ A strength of a soil layer: φ′, c′ or c_u. Without any of them its comparison with soundings and tests compares 0.
pub fn layer_strength(layer: &SoilLayer) -> Need {
    Need {
        path: id_path("layers", &layer.id, "phiPrimeDeg"),
        en: "strength of the soil layer, φ′, c′ or c_u",
        de: "Festigkeit der Bodenschicht, φ′, c′ oder c_u",
        given: layer.phi_prime_deg != 0.0 || layer.cohesion_effective != 0.0 || layer.cohesion_undrained != 0.0,
    }
}

/// 🏋️ The vertical loads a footing rests on: at least one load case, and in each one a permanent vertical load, because a footing always carries at least its own weight.
pub fn footing_loads(footing: &SpreadFoundation) -> Vec<Need> {
    let path = id_path("footings", &footing.id, "loadCases");
    if footing.load_cases.is_empty() {
        return vec![Need { path, en: "load case of the footing", de: "Lastfall des Fundaments", given: false }];
    }
    footing.load_cases.iter().flat_map(|case| case_loads(footing, case)).collect()
}

/// 🏋️ The loads of one load case: first its permanent vertical load, then every variable action, which needs a load of its own.
pub fn case_loads(footing: &SpreadFoundation, case: &FoundationLoadCase) -> Vec<Need> {
    let path = format!("footings[id={}].loadCases[id={}]", footing.id, case.id);
    let permanent = Need { path: format!("{path}.verticalPermanent"), en: "permanent vertical load V_G,k", de: "ständige Vertikallast V_G,k", given: case.vertical_permanent != 0.0 };
    let variable = case.variable_actions.iter().map(|action| variable_load(format!("{path}.variableActions[id={}].vertical", action.id), action.vertical != 0.0 || action.horizontal != 0.0 || action.moment != 0.0));
    std::iter::once(permanent).chain(variable).collect()
}

/// 🌊️ The load of one variable action: a listed action without any load is a forgotten entry, because the action would otherwise not be listed.
pub fn variable_load(path: String, given: bool) -> Need {
    Need { path, en: "load of the variable action", de: "Last der veränderlichen Einwirkung", given }
}

/// 🌍️ The check that a soil layer contains `depth` below this row: a depth outside the entered profile is an input error, because the other results of the row then rest on a layer that is not there.
pub fn ground_gap(doc: &En1997Snapshot, owner: &Owner<'_>, depth: f64) -> Option<CheckResult> {
    let covered = doc.layers.iter().any(|layer| (layer.depth_top..=layer.depth_bottom).contains(&depth));
    (!covered).then(|| {
        let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
        let used = layer_at(&doc.layers, depth).map_or_else(
            || loc("No soil layer is entered, so no check of this row that needs the ground runs.", "Es ist keine Bodenschicht eingegeben, daher läuft kein Nachweis dieser Zeile, der den Baugrund braucht."),
            |layer| loc(&format!("The other results of this row use layer '{}' and do not hold for this depth.", layer.id), &format!("Die übrigen Ergebnisse dieser Zeile verwenden Schicht '{}' und gelten für diese Tiefe nicht.", layer.id)),
        );
        let verification = owner.inputs("Soil layer at the governing depth", "Bodenschicht in der maßgebenden Tiefe");
        let subject = owner.subject("layers");
        CheckResult::assess(verification.id, verification.part, verification.clause, subject.clone(), verification.title)
            .evidence_only(CheckStatus::Fail)
            .annex(owner.annex)
            .explanation(loc(&format!("No soil layer contains the depth {depth:.2} m. {}", used.en), &format!("Keine Bodenschicht enthält die Tiefe {} m. {}", semio_s_plugin_norm_compliance::german_number(format_args!("{depth:.2}")), used.de)))
            .remedy(Remedy::advisory(subject, loc(&format!("Enter the soil layers down to at least {depth:.2} m."), &format!("Die Bodenschichten bis mindestens {} m Tiefe eingeben.", semio_s_plugin_norm_compliance::german_number(format_args!("{depth:.2}"))))))
            .build()
    })
}
