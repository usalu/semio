//! 🧮️ Controlled native EXPRESS evaluator and the structural population validation over the canonical program.

pub use semio_s_artifact_stdio_ifc4x3_express::{ast, ifc4x3_express_program, metadata, IFC4X3_NATIVE_EXPRESS_EXECUTION, IFC4X3_NATIVE_EXPRESS_IMPLEMENTATION, IFC4X3_RETAINED_EXPRESS_IMPLEMENTATION, IFC4X3_RETAINED_EXPRESS_RECEIVING_IMPLEMENTATION};
#[path = "../evaluator.rs"]
pub mod evaluator;
#[path = "../population.rs"]
pub mod population;
pub use evaluator::{ExpressAggregateKind, ExpressControl, ExpressData, ExpressEvaluationError, ExpressEvaluator, ExpressLogical, ExpressProgress, ExpressResult, ExpressScope, ExpressValue};
pub use population::{prepare_ifc4x3_express, validate_ifc4x3_express, validate_ifc4x3_express_with_program, ExpressDiagnostic, ExpressPhysicalConformance, ExpressRuleKind, ExpressRuleOutcome, ExpressRuleResult, IfcExpressValidation};
