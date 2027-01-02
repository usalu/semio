use semio_framework_tool_run::ToolRunIdentity;

pub(super) fn may_bind(current: Option<ToolRunIdentity>, incoming: ToolRunIdentity) -> bool {
    current.is_none_or(|current| current.id.app_instance_id == incoming.id.app_instance_id && (current.id.run, current.generation) < (incoming.id.run, incoming.generation))
}

pub(super) fn owns(current: Option<ToolRunIdentity>, identity: ToolRunIdentity) -> bool {
    current == Some(identity)
}

pub(super) fn cancellation_observed(busy: bool) -> bool {
    !busy
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_tool_run::ToolRunId;

    #[test]
    fn current_job_and_binding_follow_neutral_cases() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("ownership-cases.json")).unwrap();
        for row in rows {
            let decode = |value: &serde_json::Value| {
                if value.is_null() { None } else {
                    Some(ToolRunIdentity { id: ToolRunId { app_instance_id: value[0].as_u64().unwrap() as u32, run: value[1].as_u64().unwrap() }, generation: value[2].as_u64().unwrap() as u32, base_revision: [value[3].as_u64().unwrap() as u8; 32] })
                }
            };
            let current = decode(&row["current"]);
            let incoming = decode(&row["incoming"]).unwrap();
            let bind = may_bind(current, incoming);
            assert_eq!(bind, row["bind"].as_bool().unwrap(), "{}", row["name"]);
            assert_eq!(owns(if bind { Some(incoming) } else { current }, incoming), row["owns"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
    #[test]
    fn cancelled_job_waits_for_the_preview_store() {
        use crate::editor::rewriting::preview::{PreviewRequest, PreviewStore};
        use crate::editor::rewriting::examples::growing_rule;
        use semio_s_trinity_port_graph_rewriting::Outcome;
        let mut store = PreviewStore::default();
        store.request(PreviewRequest { rule: growing_rule(), layout: Default::default(), bindings: Default::default(), selected: None, graph: std::sync::Arc::new(Default::default()), digest: 91 });
        store.cancel();
        assert!(!cancellation_observed(store.busy()));
        store.advance(1);
        assert!(cancellation_observed(store.busy()));
        assert!(matches!(store.shown().and_then(|shown| shown.outcome.as_ref()), Some(Outcome::Cancelled)));
    }

}
