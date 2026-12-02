//! 🧪 Shared-formula ingress regression input for the existing XLSX formula-laws module.

fn shared_restore_ingress_input(base: &XlsxSnapshot) -> (XlsxMutation, XlsxSnapshot, XlsxMutation, XlsxMutation) {
    let forward = remove_cell_at(base, "Sheet1", 2, 1);
    let inverse = ::semio_os_kernel::ColdMutation::inverse(&forward, base).expect("master removal has an inverse");
    assert_eq!(inverse.len(), 1);
    let intact = inverse.into_iter().next().unwrap();
    let XlsxMutation::RestoreSharedFormula(mut payload) = intact.clone() else {
        panic!("the master inverse must restore the shared group");
    };
    assert!(payload.followers.len() >= 2);
    assert_eq!(payload.followers.len(), payload.members.len());
    payload.followers.pop();
    payload.members.pop();
    let forged = XlsxMutation::RestoreSharedFormula(payload);
    let mut post = base.clone();
    assert!(apply_xlsx_mutation(&mut post, &forward).messages().is_empty());
    (forward, post, intact, forged)
}

#[semio_framework_async_macros::async_test]
async fn shared_restore_ingress_fixture_has_a_usable_typed_inverse() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    let base = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/📋️shared-formulas/📊️workbook.xlsx")).unwrap();
    let (forward, post, inverse, forged) = shared_restore_ingress_input(&base);
    assert_ne!(inverse, forged);
    let mut restored = post.clone();
    assert!(apply_xlsx_mutation(&mut restored, &inverse).messages().is_empty());
    assert_eq!(restored, base);
    assert!(apply_xlsx_mutation(&mut restored, &forward).messages().is_empty());
    assert_eq!(restored, post);
}
