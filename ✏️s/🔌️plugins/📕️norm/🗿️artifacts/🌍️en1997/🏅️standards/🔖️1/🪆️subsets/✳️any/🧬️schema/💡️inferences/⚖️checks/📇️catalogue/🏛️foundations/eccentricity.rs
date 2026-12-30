use semio_s_artifact_norm_en1997_model::PrecautionConclusion;

/// 🧾 Whether the documented precautions cover the eccentricity of a rectangular footing (EN 1997-1 6.5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrecautionReview { WithinThird, Unverified, Adequate, Inadequate }

impl PrecautionReview {
    /// 🗣️ The finding as a sentence.
    pub fn finding(self) -> crate::LocalizedCopy {
        match self {
            Self::WithinThird => crate::loc("The eccentricity stays within the share of the width up to which no special precautions are needed.", "Die Ausmitte bleibt innerhalb des Anteils der Breite, bis zu dem keine besonderen Maßnahmen nötig sind."),
            Self::Unverified => crate::loc("The evidence of special precautions is incomplete.", "Der Nachweis besonderer Maßnahmen ist unvollständig."),
            Self::Adequate => crate::loc("The special precautions are assessed as adequate.", "Die besonderen Maßnahmen sind als ausreichend beurteilt."),
            Self::Inadequate => crate::loc("The special precautions are assessed as inadequate.", "Die besonderen Maßnahmen sind als nicht ausreichend beurteilt."),
        }
    }
}

/// 📏 Share of the width up to which an eccentricity needs no special precautions, with the registry row to cite; a review that rests on adequate precautions does not cite it.
pub fn share_without_precautions() -> (f64, Vec<&'static str>) {
    crate::catalogue::cited("6.5.4.eccentricity-ratio")
}

/// 📏 Reviews the declared evidence, independently on each axis: adequate documented precautions meet 6.5.4 at every eccentricity, so only they do not rest on that share.
pub fn precaution_review(e: f64, dimension: f64, reference: &str, assessment: &str, conclusion: &str) -> PrecautionReview {
    if !e.is_finite() || !dimension.is_finite() || dimension <= 0.0 { return PrecautionReview::Unverified; }
    let recorded = !reference.trim().is_empty() && !assessment.trim().is_empty();
    match conclusion {
        "adequate" if recorded => PrecautionReview::Adequate,
        _ if e.abs() <= dimension * share_without_precautions().0 => PrecautionReview::WithinThird,
        "inadequate" if recorded => PrecautionReview::Inadequate,
        _ => PrecautionReview::Unverified,
    }
}

/// 🕳️ The entries that keep a review open, each as its catalogue key, its document field and what to enter: a conclusion that is neither of the two known words at every eccentricity, and beyond the third of the width every blank entry.
pub fn open_evidence(review: PrecautionReview, reference: &str, assessment: &str, conclusion: &str) -> Vec<(&'static str, &'static str, crate::LocalizedCopy)> {
    let blank = |text: &str| text.trim().is_empty();
    let beyond = review == PrecautionReview::Unverified;
    let [adequate, inadequate] = [PrecautionConclusion::Adequate, PrecautionConclusion::Inadequate].map(PrecautionConclusion::labels);
    let mut open = Vec::new();
    if beyond && blank(reference) {
        open.push(("precaution_reference", "precautionReference", crate::loc("Enter the evidence reference of the special precautions.", "Den Nachweis der besonderen Maßnahmen angeben.")));
    }
    if beyond && blank(assessment) {
        open.push(("precaution_assessment", "precautionAssessment", crate::loc("Enter the assessment of the special precautions.", "Die Beurteilung der besonderen Maßnahmen angeben.")));
    }
    if beyond && blank(conclusion) {
        open.push(("precaution_conclusion", "precautionConclusion", crate::loc(&format!("Enter the precaution conclusion: “{}” or “{}”.", adequate.label_en, inadequate.label_en), &format!("Das Ergebnis der besonderen Maßnahmen angeben: „{}“ oder „{}“.", adequate.label_de, inadequate.label_de))));
    }
    if !blank(conclusion) && !matches!(conclusion, "adequate" | "inadequate") {
        open.push(("precaution_conclusion", "precautionConclusion", crate::loc(&format!("The precaution conclusion \"{conclusion}\" is unknown; enter “{}” or “{}”.", adequate.label_en, inadequate.label_en), &format!("Das Ergebnis der besonderen Maßnahmen \"{conclusion}\" ist unbekannt; „{}“ oder „{}“ eingeben.", adequate.label_de, inadequate.label_de))));
    }
    open
}

/// 🗣️ What to enter for the open evidence as one text that follows the finding; empty when nothing is open.
pub fn open_evidence_text(open: &[(&'static str, &'static str, crate::LocalizedCopy)]) -> crate::LocalizedCopy {
    let joined = |text: fn(&crate::LocalizedCopy) -> &str| open.iter().map(|(_, _, copy)| format!(" {}", text(copy))).collect::<String>();
    crate::loc(&joined(|copy| &copy.en), &joined(|copy| &copy.de))
}
