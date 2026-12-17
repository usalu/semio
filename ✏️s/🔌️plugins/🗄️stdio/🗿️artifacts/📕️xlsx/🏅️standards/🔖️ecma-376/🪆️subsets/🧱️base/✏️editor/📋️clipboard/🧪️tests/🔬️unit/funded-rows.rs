
mod tests {
    use super::super::*;
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::funded_rows::FundedClipboardRows;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_framework_value::retirement::controlled::ControlledRetirement;

    #[test]
    fn funded_rows_match_parser_and_retire_at_boundaries() {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1 << 30);
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/funded-rows.json")).unwrap();
        let mut cases: Vec<(String, Vec<Vec<String>>)> = fixture.as_array().unwrap().iter().map(|case| (case["text"].as_str().unwrap().to_owned(), serde_json::from_value(case["rows"].clone()).unwrap())).collect();
        cases.push(("é".repeat(5000), vec![vec!["é".repeat(5000)]]));
        let dense: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/funded-dense.json")).unwrap();
        let count = dense["fieldCount"].as_u64().unwrap() as usize;
        let field = dense["field"].as_str().unwrap();
        let maximum_bytes = dense["maximumRetainedBytes"].as_u64().unwrap() as usize;
        cases.push((vec![field; count].join("\t"), vec![vec![field.to_owned(); count]]));
        for (text, expected) in cases {
            assert_eq!(parse_tab_separated(&text).unwrap(), expected);
            let mut owner = FundedClipboardRows::new(&text).unwrap();
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
            let turn = wallet.run(denied, 1024, |effect| owner.step(&text, effect)).unwrap().unwrap().output;
            assert_eq!(turn.work, 0);
            assert_eq!(owner.position(), 0);
            let substitute = text.clone();
            let turn = wallet.run(grant, 1024, |effect| owner.step(&substitute, effect)).unwrap().unwrap().output;
            assert!(turn.result.is_err());
            wallet.run(grant, 1024, |effect| owner.step(&text, effect)).unwrap().unwrap().output.result.unwrap();
            if text.starts_with('é') { wallet.run(grant, 1024, |effect| owner.step(&text, effect)).unwrap().unwrap().output.result.unwrap(); }
            let position = owner.position();
            let denied_capacity = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
            let turn = wallet.run(denied_capacity, 1024, |effect| owner.step(&text, effect)).unwrap().unwrap().output;
            assert_eq!(turn.work, 0);
            assert_eq!(owner.position(), position);
            let mut retained_capacity = 0;
            for _ in 0..300_000 {
                if owner.is_ready() { break; }
                let turn = wallet.run(grant, 1024, |effect| owner.step(&text, effect)).unwrap().unwrap().output;
                let progress = turn.result.unwrap().progress();
                assert!(progress.fits(grant));
                retained_capacity += progress.retained_capacity_bytes;
            }
            assert!(owner.is_ready());
            if expected[0].len() == count {
                assert!(retained_capacity <= maximum_bytes, "dense clipboard retained {retained_capacity} bytes");
            }
            let tape = owner.bytes().unwrap().retained_bytes();
            let mut bytes = Vec::with_capacity(tape.len());
            while bytes.len() < tape.len() {
                let offset = bytes.len();
                let work = tape.get_source_work_demand(offset).unwrap();
                let turn = wallet.run(grant, work, |effect| {
                    let page = tape.contiguous_source_step(offset, effect.remaining_work_units().unwrap());
                    assert!(effect.performed(u64::try_from(page.work).unwrap()).unwrap());
                    page
                }).unwrap().unwrap().output;
                assert_eq!(turn.work, u128::from(work));
                bytes.extend_from_slice(turn.result.unwrap().unwrap());
            }
            let mut field_start = 0;
            let fields: Vec<String> = owner.field_ends().unwrap().iter().map(|&field_end| {
                let field = std::str::from_utf8(&bytes[field_start..field_end]).unwrap().to_owned();
                field_start = field_end;
                field
            }).collect();
            assert_eq!(field_start, bytes.len());
            let ends: Vec<usize> = owner.row_ends().unwrap().iter().copied().collect();
            let mut start = 0;
            let actual: Vec<Vec<String>> = ends.into_iter().map(|end| { let row = fields[start..end].to_vec(); start = end; row }).collect();
            assert_eq!(actual, expected);
            let mut close = ControlledRetirement::new(owner).unwrap_or_else(|_| panic!("retirement supported"));
            for _ in 0..300_000 {
                if close.terminal_is_empty() { break; }
                let (turn, _) = wallet.run_settled(grant, 1024, |effect| close.step(grant.maximum_copy_bytes, effect)).unwrap().unwrap();
                turn.result.unwrap();
            }
            assert!(close.terminal_is_empty());
        }
    }
    #[test]
    fn funded_rows_cancel_every_early_transition() {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 1 << 30);
        let text = "é\t\"b\"\"c\"\r\nx\ty";
        for steps in 0..80 {
            let mut owner = FundedClipboardRows::new(text).unwrap();
            for _ in 0..steps {
                if owner.is_ready() { break; }
                wallet.run(grant, 1024, |effect| owner.step(text, effect)).unwrap().unwrap().output.result.unwrap();
            }
            let mut close = ControlledRetirement::new(owner).unwrap_or_else(|_| panic!("retirement supported"));
            for _ in 0..100_000 {
                if close.terminal_is_empty() { break; }
                let (turn, _) = wallet.run_settled(grant, 1024, |effect| close.step(grant.maximum_copy_bytes, effect)).unwrap().unwrap();
                turn.result.unwrap();
            }
            assert!(close.terminal_is_empty(), "cancellation at transition {steps}");
        }
    }

}
