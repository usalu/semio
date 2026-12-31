    #[test]
    fn a_ladder_call_batches_steps_as_the_shared_cases_say() {
        let cases: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🧫️fixtures/hydration-batch.json")).expect("corpus");
        for case in cases.as_array().expect("cases") {
            let open = super::hydration_batch_open(case["stop"].as_bool().expect("stop"), case["items"].as_u64().expect("items") as usize, case["elapsed"].as_u64(), case["slice"].as_u64().expect("slice"));
            assert_eq!(open, case["open"].as_bool().expect("open"), "{}", case["id"]);
        }
    }
