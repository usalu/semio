//! 🧪️ A domain field named `source` must remain distinct from the patch owner's source selector.
use semio_framework_replication_retained::{retained_empty_option_patch, retained_row_patch};
use semio_framework_replication_retained::retained::patch::RetainedRowPatch;
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[derive(semio_framework_value::RetireOwned)]
struct Row { source: String }
#[derive(Default, semio_framework_value::RetireOwned)]
struct Patch { source: Option<String> }
retained_empty_option_patch!(Patch { source });
retained_row_patch!(pub fields for Patch => Row { source: String });

#[test]
fn a_source_field_exchanges_the_authored_value() {
    let mut row = Row { source: "original".into() };
    let mut patch = Patch { source: Some("updated".into()) };
    let demand = patch.exchange_demand(0).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
    let progress = patch.exchange_field(&mut row, 0, semio_framework_mutation_diff::testing_apply_capability(), grant).unwrap();
    assert!(progress.fits(grant));
    assert_eq!(row.source, "updated");
    assert_eq!(patch.source.as_deref(), Some("original"));
}
