//! 🔢️ Ranges of the counts the model runs through piece by piece: beyond them the per-piece checks and drawings are left out and the row is open. The limits belong to this model, not to EN 1993.

use super::{loc, CheckReport, CheckResult, CheckStatus, ClauseId, En1993Snapshot, Remedy, SubjectRef};
use semio_s_artifact_norm_en1993_model::{FastenedJoint, FormingGain, JointKind, JointPlate, JointRow, SteelJoint};
use semio_s_plugin_norm_compliance::AnnexChoice;

/// 🔩️ The most bolt rows of one joint or plate.
pub const BOLT_ROWS: u32 = 50;

/// 🔩️ The most bolts of one bolt row.
pub const BOLTS_PER_ROW: u32 = 20;

/// 🪛️ The most fasteners of one connection of thin sheets.
pub const FASTENERS: u32 = 500;

/// 🥫️ The most bends of one cold-formed section.
pub const BENDS: u32 = 100;

type Count = (&'static str, u32, u32, &'static str, &'static str);

fn grid(rows: u32, per_row: u32) -> [Count; 2] {
    [("boltRows", rows, BOLT_ROWS, "Number of bolt rows", "Anzahl der Schraubenreihen"), ("boltsPerRow", per_row, BOLTS_PER_ROW, "Number of bolts per row", "Anzahl der Schrauben je Reihe")]
}

fn row_bolts(r: &JointRow) -> [Count; 1] {
    [("bolts", r.bolts, BOLTS_PER_ROW, "Number of bolts", "Anzahl der Schrauben")]
}

fn fastened(f: &FastenedJoint) -> [Count; 1] {
    [("count", f.count, FASTENERS, "Number of fasteners", "Anzahl der Verbindungsmittel")]
}

fn forming(g: &FormingGain) -> [Count; 1] {
    [("bends", g.bends, BENDS, "Number of bends", "Anzahl der Biegungen")]
}

fn holds(counts: &[Count]) -> bool {
    counts.iter().all(|(_, count, most, ..)| count <= most)
}

/// 🔩️ Whether the bolt grid of `j` can be run through bolt by bolt.
pub fn joint_holds(j: &SteelJoint) -> bool {
    holds(&grid(j.bolt_rows, j.bolts_per_row))
}

/// 🔩️ Whether the bolt grid of `p` can be run through bolt by bolt.
pub fn plate_holds(p: &JointPlate) -> bool {
    holds(&grid(p.bolt_rows, p.bolts_per_row))
}

/// 🔩️ Whether the bolts of the row `r` can be drawn one by one.
pub fn row_holds(r: &JointRow) -> bool {
    holds(&row_bolts(r))
}

/// 🪛️ Whether the fasteners of `f` can be drawn one by one.
pub fn fastened_holds(f: &FastenedJoint) -> bool {
    holds(&fastened(f))
}

/// 🥫️ Whether the yield strength of `g` can be drawn over its bends.
pub fn forming_holds(g: &FormingGain) -> bool {
    holds(&forming(g))
}

fn open(report: &mut CheckReport, annex: AnnexChoice, collection: &str, id: &str, part: &'static str, counts: &[Count]) {
    for (field, count, most, en, de) in counts.iter().filter(|(_, count, most, ..)| count > most) {
        let subject = || SubjectRef::new(id, format!("{collection}[id={id}].{field}"), loc(en, de));
        report.push(
            CheckResult::assess(format!("en1993.input.{collection}.{id}.model-range.{field}"), part, ClauseId::new("EN 1993", "§1", "input"), subject(), loc(&format!("Range of the model: {en}"), &format!("Bereich des Modells: {de}")))
                .annex(annex)
                .explanation(loc(
                    &format!("{en} = {count} lies outside the range of our model (at most {most}; a limit of this program, not of EN 1993). The checks and drawings that go through the pieces one by one are left out for this row."),
                    &format!("{de} = {count} liegt außerhalb des Bereichs unseres Modells (höchstens {most}; eine Grenze dieses Programms, nicht der EN 1993). Nachweise und Zeichnungen, die die Teile einzeln durchgehen, entfallen für diese Zeile."),
                ))
                .status(CheckStatus::UnverifiedBasis)
                .remedy(Remedy::advisory(subject(), loc(&format!("Correct the number or split the row; at most {most}."), &format!("Anzahl berichtigen oder die Zeile aufteilen; höchstens {most}."))))
                .build(),
        );
    }
}

/// 🔢️ Appends one open row for every count beyond the range of the model.
pub fn push_model_range(report: &mut CheckReport, document: &En1993Snapshot) {
    let annex = document.annex;
    document.joints.iter().filter(|j| j.kind != JointKind::Welded).for_each(|j| open(report, annex, "joints", &j.id, "DIN EN 1993-1-8", &grid(j.bolt_rows, j.bolts_per_row)));
    document.joint_plates.iter().for_each(|p| open(report, annex, "jointPlates", &p.id, "DIN EN 1993-1-8", &grid(p.bolt_rows, p.bolts_per_row)));
    document.joint_rows.iter().for_each(|r| open(report, annex, "jointRows", &r.id, "DIN EN 1993-1-8", &row_bolts(r)));
    document.fastened_joints.iter().for_each(|f| open(report, annex, "fastenedJoints", &f.id, "DIN EN 1993-1-3", &fastened(f)));
    document.forming_gains.iter().for_each(|g| open(report, annex, "formingGains", &g.id, "DIN EN 1993-1-3", &forming(g)));
}
