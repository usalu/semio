//! 🧪️ `apply-batch` laws over the committed quintets, written and cross-checked by the ticket's independent Python oracle.

use crate::fixtures::{self, Case};

fn case(directory: &'static str) -> Case {
    Case::load("apply-batch", directory, || unreachable!("these quintets are written by the Python oracle"))
}

#[semio_framework_async_macros::async_test]
async fn committed_batches_apply_and_restore_exactly() {
    for directory in ["🧺️bulk/🧾️apply-batch/✅️edits", "🧺️bulk/🧾️apply-batch/✅️deletes"] {
        let case = case(directory);
        fixtures::assert_forward(&case);
        fixtures::assert_inverse(&case);
        fixtures::assert_canonical(&case);
        fixtures::assert_outcome(&case);
        fixtures::assert_diff(&case);
        fixtures::assert_diff_canonical(&case);
        fixtures::assert_diff_applies(&case);
        fixtures::assert_semantics(&case).await;
        fixtures::assert_laws(&case).await;
        fixtures::assert_inverse_sum(&case);
    }
}

#[semio_framework_async_macros::async_test]
async fn a_refused_mutation_refuses_the_batch() {
    let case = case("🧺️bulk/🧾️apply-batch/⛔️missing");
    fixtures::assert_forward(&case);
    fixtures::assert_canonical(&case);
    fixtures::assert_outcome(&case);
    fixtures::assert_diff(&case);
}
