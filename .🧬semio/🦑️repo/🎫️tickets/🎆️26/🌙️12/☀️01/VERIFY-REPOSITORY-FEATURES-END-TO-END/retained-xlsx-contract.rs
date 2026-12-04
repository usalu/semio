//! 🧪 The mounted XLSX mutation family must supply the retained Store preparation contract.
use semio_os_kernel::{mutation_apply_preparation_factory, RetainedDiff, RetainedMutation};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;

fn assert_retained_diff<D: RetainedDiff<XlsxSnapshot>>() {}
fn assert_retained_mutation<M: RetainedMutation<XlsxSnapshot>>() {}

#[test]
fn xlsx_supplies_retained_store_preparation() {
    assert_retained_diff::<XlsxDiff>();
    assert_retained_mutation::<XlsxMutation>();
    let _factory = mutation_apply_preparation_factory::<XlsxSnapshot, XlsxMutation>();
}
