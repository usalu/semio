//! ↩️ Inverse for `remove-beam`: its stud rows in descending order, then the beam. The steps of an inverse are applied from last to first, so the beam is back before its studs and every stud returns to its own position, also between the studs of other beams.
use crate::remove_beam::RemoveBeam;
use crate::insert_beam::InsertBeam;
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_artifact_norm_en1994_mut_stud_rows::insert_stud::InsertStud;

pub fn inverse<Op>(payload: &RemoveBeam, base: &En1994Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<InsertBeam> + From<InsertStud> {
    let Some(index) = base.beams.iter().position(|row| row.id == payload.id) else {
        return Ok(Vec::new());
    };
    let mut restore: Vec<Op> = super::diff::owned_studs(payload, base).into_iter().rev().map(|at| Op::from(InsertStud { index: at, item: base.studs[at].clone() })).collect();
    restore.push(Op::from(InsertBeam { index, beam: base.beams[index].clone() }));
    Ok(restore)
}
