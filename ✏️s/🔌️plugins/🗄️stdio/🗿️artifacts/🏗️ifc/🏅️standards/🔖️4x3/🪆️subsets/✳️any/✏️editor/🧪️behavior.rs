//! 🧪️ IFC4x3 editor integration laws.
#![allow(unused_imports)]
include!("🧪️support.rs");
#[path = "tests.rs"]
mod tests;

#[test]
fn a_new_document_exports_and_reopens_as_native_ifc4x3() {
    let create = Ifc4x3AnyEditor::reference_birth().expect("new IFC document");
    let blank = create().expect("create a blank model");
    assert!(blank.entities.is_empty());
    let bytes = Ifc4x3AnyEditor::encode_natural_file(&blank).expect("export a new model");
    let reopened = Ifc4x3AnyEditor::decode_natural_file(&bytes).expect("reopen the exported model");
    assert_eq!(reopened, blank);
}
