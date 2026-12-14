//! 🧪️ Retained EXPRESS machine laws over the IFC-domain rules run against the published rules surface.
#![cfg(test)]
use semio_s_artifact_stdio_ifc4x3_rules::*;
use semio_s_artifact_stdio_ifc4x3_step as io;
use semio_s_artifact_stdio_ifc4x3_rules::NewMachine;
use semio_s_artifact_stdio_ifc4x3_rules::{ast::*, overlay::*, receive::PopulationReceiver};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneClose, RetainedCloneGrant, RetainedCloneStep}};
use std::{cmp::Ordering, mem::size_of};
#[path = "../../retained-tests.rs"]
mod retained_tests;
#[path = "../../receive-tests.rs"]
mod receive_tests;
#[path = "../../machine-tests.rs"]
mod machine_tests;
#[path = "../../machine-model-tests.rs"]
mod machine_model_tests;
#[path = "../../machine-local-tests.rs"]
mod local_tests;
#[path = "../../machine-custody-tests.rs"]
mod custody_tests;
#[path = "../../machine-aggregate-tests.rs"]
mod aggregate_tests;
#[path = "../../machine-typeof-tests.rs"]
mod typeof_tests;
#[path = "../../machine-root-tests.rs"]
mod root_tests;
