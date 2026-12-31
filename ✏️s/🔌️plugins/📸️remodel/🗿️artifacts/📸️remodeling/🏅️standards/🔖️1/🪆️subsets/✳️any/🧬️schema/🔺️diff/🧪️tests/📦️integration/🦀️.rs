//! 🧪️ Public remodeling diff and retained parameter laws.

use semio_os_kernel as protocol;
use protocol::{DiffAlgebra, MutationDiff};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::*;
use semio_s_artifact_remodel_remodeling_model_diff::standards::v1::subsets::any::schema::diff::*;
use semio_framework_value_testing_allocator as _;

#[path = "../🦀️.rs"]
mod retained_test_support;
#[path = "../🔬️unit/🦀️.rs"]
mod diff_laws;
#[path = "../⚙️retained-params/🦀️.rs"]
mod retained_params_tests;
