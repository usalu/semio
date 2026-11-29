

    /// 🧪️ Builds the JSON `args` an `interactionSelect`/`interactionHover` dispatch carries — the
    /// `targets` arg is itself a JSON-encoded string (an `ActionArgDef::text`, matching
    /// `interaction_action_definitions`'s declaration), not a nested JSON array.
    #[doc(hidden)]
pub fn interaction_target_args(extra: Value, id: &str) -> DslValue {
        let targets = serde_json::to_string(&vec![InteractionTarget { granularity: "item".into(), id: id.into() }]).expect("targets serialize");
        let mut object = semio_framework_value::DslValue::from(&extra);
        if let semio_framework_value::DslValue::Object(entries) = &mut object {
            entries.retain(|(key, _)| key != "targets");
            entries.push(("targets".to_string(), semio_framework_value::DslValue::String(targets)));
        }
        object
    }

    /// 🔀️ The exact effect every app's `interaction_select_effect` builds — a guest asking the host
    /// to replay one framework interaction verb.
    #[doc(hidden)]
pub fn inline_interaction_select(args: DslValue) -> Effect {
        Effect::ReplayShellCommand { action_id: INTERACTION_SELECT_ACTION_ID.into(), args: Some(args) }
    }
