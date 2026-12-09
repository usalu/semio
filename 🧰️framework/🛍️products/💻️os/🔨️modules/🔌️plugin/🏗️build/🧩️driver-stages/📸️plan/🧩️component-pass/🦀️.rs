//! 🧩️ The boundary of the component pass: one Cargo pass of a plan compiles its packages to components. The pure plan ends here; a later stage implements the trait over the Cargo compiler, wasm-opt and jco, and nothing in this crate pretends to compile.

use super::pass_plan::{Pass, Plan};
use crate::{Stop, Text};

/// 📦️ One component a pass produced: the package and the path of its component file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built { pub package: String, pub component: String }

/// 🧩️ Compiles the packages of one pass; it reports progress and stops early once `cancelled` answers true.
pub trait ComponentPass {
    fn run(&self, pass: &Pass, progress: &dyn Fn(&Text), cancelled: &dyn Fn() -> bool) -> Result<Vec<Built>, Stop>;
}

/// 🏃️ Runs the passes of a plan one after the other in plan order, reporting `n of total` before each and stopping before the next pass once cancelled.
pub fn run_plan(plan: &Plan, pass: &dyn ComponentPass, progress: &dyn Fn(&Text), cancelled: &dyn Fn() -> bool) -> Result<Vec<Built>, Stop> {
    let total = plan.passes.len();
    let mut built = Vec::new();
    for (index, row) in plan.passes.iter().enumerate() {
        if cancelled() { return Err(Stop::Cancelled); }
        progress(&Text::new(format!("Pass {} ({} of {total})", row.id, index + 1), format!("Durchlauf {} ({} von {total})", row.id, index + 1)));
        built.extend(pass.run(row, progress, cancelled)?);
    }
    Ok(built)
}
