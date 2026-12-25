//! 🧪️ The declaration: the definition admits and the identities of standard and inference line up.

#[test]
fn the_definition_admits_and_the_standard_claims_the_extension() {
    crate::definition().expect("definition");
    assert_eq!(crate::NEST_2D_EXTENSIONS, ["nest2d"]);
}
