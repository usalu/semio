
    #[test]
    fn inline_and_generic_encoders_carry_the_same_pane_render_outcome() {
        let wire = serde_json::json!({
            "tag": "unchanged",
            "val": {
                "request": {
                    "lifetime": { "activationGeneration": "18446744073709551615", "instanceId": 3, "guestLifetime": "7" },
                    "transitionSequence": 3, "paneEpoch": 3, "refreshId": 9,
                    "windowId": "plan", "windowKindId": "plan"
                },
                "surface": { "instance": 3, "surface": "plan" },
                "revision": 8,
                "patchReceipt": {
                    "lifetime": { "activationGeneration": "18446744073709551615", "instanceId": 3, "guestLifetime": "7" },
                    "patchSequence": "18446744073709551615"
                }
            }
        });
        let mut turn = decode(&cases()[0]);
        turn.status = semio_framework_kernel::TurnStatus::Idle;
        turn.pane_render_outcome = Some(serde_json::from_value(wire.clone()).unwrap());
        assert_eq!(turn.validate_pane_render_outcome(), Ok(()));
        let raw: serde_json::Value = serde_json::from_slice(&encode(&turn).unwrap()).unwrap();
        assert_eq!(raw["Ok"]["paneRenderOutcome"], wire);
        let generic = serde_json::to_value(&turn).unwrap();
        assert_eq!(raw["Ok"], generic);
        turn.status = semio_framework_kernel::TurnStatus::MoreWork;
        assert!(turn.validate_pane_render_outcome().is_err());
    }
