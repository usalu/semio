//! 📚️ IFC-domain frame kinds of the retained machine: header normalization, domain checks, population rule lanes and procedural root reads, plus the local-rule candidate adapter.

pub use semio_s_artifact_stdio_ifc4x3_machine::machine::{self, *};
pub use semio_s_artifact_stdio_ifc4x3_machine::{admission, ast, ifc4x3_express_program, metadata, overlay, program_index, receive, retained, IFC4X3_NATIVE_EXPRESS_EXECUTION, IFC4X3_NATIVE_EXPRESS_IMPLEMENTATION, IFC4X3_RETAINED_EXPRESS_IMPLEMENTATION, IFC4X3_RETAINED_EXPRESS_RECEIVING_IMPLEMENTATION};
use ast::*;
use overlay::*;
use receive::PopulationReceiver;
use retained::*;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{
    RetirementDemand, ValueError,
    retained_clone::{RetainedCloneClose, RetainedCloneGrant, RetainedCloneStep},
};
use std::{cmp::Ordering, mem::size_of};

include!("../machine-domain.rs");
include!("../machine-rules.rs");
include!("../machine-root.rs");
#[path = "../local.rs"]
pub mod local;

/// 🧵 Executes the frame kinds the machine core delegates to the IFC domain.
pub fn execute_domain(machine: &mut RetainedMachine, frame: Frame, env: &MachineEnvironment<'_>) -> Result<(), ValueError> {
    match frame.kind {
        Kind::RootRead => root_read(machine, frame, env),
        Kind::Dependency => dependency(machine, frame),
        Kind::PreparedQuery => prepared_query(machine, frame, env),
        Kind::Header => header(machine, frame, env),
        Kind::Normalize => normalize(machine, frame, env),
        Kind::Domain => domain(machine, frame, env),
        Kind::Select => select_domain(machine, frame, env),
        Kind::Population | Kind::TypeRules | Kind::Bound | Kind::InverseRule | Kind::UniqueRule | Kind::Global | Kind::Record | Kind::AggregateUnique => population_rules(machine, frame, env),
        _ => Err(refusal("express.foreign-kind")),
    }
}

/// 🏗️ Constructs the retained machine whose IFC-domain frame kinds this crate executes.
pub trait NewMachine {
    fn new(program: &'static ExpressProgram) -> Self;
}
impl NewMachine for RetainedMachine {
    fn new(program: &'static ExpressProgram) -> Self {
        RetainedMachine::with_foreign(program, execute_domain)
    }
}
