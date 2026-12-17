//! 🧭️ Pure owner callback for modeled orbital surface preparation.

use super::{SanderTool, finish::{plan_supported_finish, PreparedSurface, VacuumHold}};

/// 🪵️ Modeled processing evidence retains the consumed revision and unchanged solid.
#[derive(Clone, Debug)]
pub struct SurfaceOutcome<T> { pub piece: T, pub preparation: PreparedSurface }

/// 🪚️ Revalidates material, workholding and authored coverage before forwarding the input.
pub fn apply_orbital_coverage<T: Clone>(piece:&T,stock:[[f64;3];2],certified_timber:bool,tool:SanderTool,hold:VacuumHold,coverage:[[f64;2];2],occupied:&[[[f64;3];2]],tolerance:f64)->Option<SurfaceOutcome<T>> {
    if !coverage.into_iter().flatten().all(f64::is_finite) { return None; }
    let preparation=plan_supported_finish(stock,certified_timber,tool,hold,occupied,tolerance)?;
    if !(0..2).all(|side|(0..2).all(|axis|(coverage[side][axis]-preparation.covered_xy[side][axis]).abs()<=tolerance)) {return None;}
    Some(SurfaceOutcome {piece:piece.clone(),preparation})
}
