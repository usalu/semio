
mod tests {
    use super::super::*;
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::funded_input::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use semio_plugin::{MediaClass, MediaForm, MediaType};

    #[test]
    fn fragment_route_is_paid_and_preserves_native_input() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/funded-input.json")).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1 << 20);
        for case in cases.as_array().unwrap() {
            let fragment = ClipboardFragment { schema: case["schema"].as_str().unwrap().into(), media_type: MediaType { class: MediaClass::Text, form: MediaForm::Document }, dsl_text: case["text"].as_str().unwrap().into(), pack_bytes: Some(vec![1, 2, 3]), source_app: String::new(), label: String::new() };
            let mut rows = None;
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
            let turn = wallet.run(denied, 1, |effect| admit(&fragment, &mut rows, effect)).unwrap().unwrap().output;
            assert_eq!(turn.work, 0);
            assert!(turn.result.unwrap().is_none());
            assert!(rows.is_none());
            let turn = wallet.run(grant, 1, |effect| admit(&fragment, &mut rows, effect)).unwrap().unwrap().output;
            let (route, progress) = turn.result.unwrap().unwrap();
            assert!(progress.fits(grant));
            assert_eq!(route == FragmentRoute::Native, case["route"] == "native");
            assert_eq!(rows.is_some(), route == FragmentRoute::Text);
            assert_eq!(fragment.pack_bytes.as_deref(), Some(&[1, 2, 3][..]));
            if let Some(rows) = rows {
                let mut close = ControlledRetirement::new(rows).unwrap_or_else(|_| panic!("retirement supported"));
                while !close.terminal_is_empty() {
                    let (turn, _) = wallet.run_settled(grant, 1024, |effect| close.step(grant.maximum_copy_bytes, effect)).unwrap().unwrap();
                    turn.result.unwrap();
                }
            }
        }
    }
}
