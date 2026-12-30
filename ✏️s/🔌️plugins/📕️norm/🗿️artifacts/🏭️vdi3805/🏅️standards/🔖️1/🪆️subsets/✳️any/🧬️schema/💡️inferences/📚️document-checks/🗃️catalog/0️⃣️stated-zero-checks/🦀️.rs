//! 0️⃣ VDI 3805 stated zeros: one failed row for each statement the document contradicts; a document without such a statement gets no row.

use super::*;

pub(super) fn check_stated_zeros(document: &Vdi3805Snapshot, out: &mut Vec<CheckResult>) {
    let statements = document.stated();
    if statements.is_empty() {
        return;
    }
    out.extend(statement_faults(statements, ZERO_PATHS, &document.zero_entries()).into_iter().map(|(index, fault)| {
        let path = &statements[index].path;
        let name = semio_s_artifact_norm_vdi3805_checks::names::field_name(path);
        let told = fault_copy(fault, &semio_s_plugin_norm_compliance::LocalizedCopy::new(name.en.clone(), name.de.clone()));
        let subject = SubjectRef::new("statedZeros", path.clone(), copy(format!("Stated 0 at {}", name.en), format!("Bestätigte 0 bei {}", name.de)));
        CheckResult::assess(format!("vdi3805.1.statedZero.{}", index + 1), part_label(1), clause("1", "4.1"), subject.clone(), copy("Stated 0", "Bestätigte 0"))
            .annex(ANNEX)
            .status(CheckStatus::Fail)
            .explanation(told)
            .remedy(Remedy::advisory(subject, copy("Withdraw the statement, or correct the entry.", "Bestätigung zurücknehmen oder den Eintrag berichtigen.")))
            .build()
    }));
}
