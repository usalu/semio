mod tests {
    use super::*;
    use crate::standards::v1::subsets::any::schema::registers::catalog::{RegisterKey, RegisterRow};
    use crate::standards::v1::subsets::any::schema::snapshot::sample_plugin;

    fn fold(program: &ProgramSnapshot, mutations: &[ProgramMutation]) -> ProgramSnapshot {
        use protocol::{ColdMutation, Mutation};
        mutations.iter().fold(program.clone(), |state, mutation| protocol::apply_diff_cold(mutation.diff(&state).diff(), &state).expect("mutation applies through the central applier"))
    }

    #[semio_framework_async_macros::async_test]
    async fn apply_template_returns_plugin_operations() {
        let template = TemplateRecord {
            header: EntityHeader::new(EntityId::new_serial("template", "Clinic Starter"), "Clinic Starter"),
            template_type: "sector".into(),
            sector: Some("healthcare".into()),
            project_type: None,
            version: "1".into(),
            content_ref: None,
            entity_kinds: vec!["stakeholder".into(), "element".into()],
            default_fields: vec!["stakeholder".into(), "room".into(), "requirement".into()],
            checklists: vec!["intake".into()],
            standards: vec!["ISO-41001".into()],
            applicability: Vec::new(),
            author_id: None,
            approval_status: ValidationStatus::Passed,
            usage_count: 0,
            last_applied: None,
            customization_notes: Vec::new(),
            related_knowledge_ids: Vec::new(),
            benchmark_ids: Vec::new(),
            license: None,
            source_organization: Some("Semio".into()),
        };
        let operations = apply_template(&template);
        assert!(!operations.is_empty());
        let program = fold(&crate::standards::v1::subsets::any::schema::snapshot::empty_plugin(), &operations);
        assert_eq!(program.stakeholders.len(), 1);
        assert_eq!(program.elements.len(), 1);
        assert_eq!(program.requirements.len(), 1);
    }

    #[semio_framework_async_macros::async_test]
    async fn template_ops_replay_on_empty_plugin() {
        let template = TemplateRecord {
            header: EntityHeader::new(EntityId::new_serial("template", "Replay"), "Replay"),
            template_type: "sector".into(),
            sector: None,
            project_type: None,
            version: "1".into(),
            content_ref: None,
            entity_kinds: vec!["function".into()],
            default_fields: vec!["function".into()],
            checklists: Vec::new(),
            standards: Vec::new(),
            applicability: Vec::new(),
            author_id: None,
            approval_status: ValidationStatus::Passed,
            usage_count: 0,
            last_applied: None,
            customization_notes: Vec::new(),
            related_knowledge_ids: Vec::new(),
            benchmark_ids: Vec::new(),
            license: None,
            source_organization: None,
        };
        let operations = apply_template(&template);
        let target = fold(&crate::standards::v1::subsets::any::schema::snapshot::empty_plugin(), &operations);
        assert_eq!(target.functions.len(), 1);
    }

    #[semio_framework_async_macros::async_test]
    async fn build_report_and_record_persists() {
        let program = sample_plugin();
        let before = program.reports.len();
        let (_, record) = build_report_and_record(&program, ReportKind::AdjacencyMatrix);
        assert_eq!(fold(&program, &[record]).reports.len(), before + 1);
    }

    #[semio_framework_async_macros::async_test]
    async fn run_analysis_and_record_persists() {
        let program = sample_plugin();
        let before = program.analyses.len();
        let (_, record) = run_analysis_and_record(&program, AnalysisKind::Risk);
        assert_eq!(fold(&program, &[record]).analyses.len(), before + 1);
    }

    #[semio_framework_async_macros::async_test]
    async fn trace_chain_follows_links() {
        let program = sample_plugin();
        let a = program.elements[0].header.id.clone();
        let b = program.elements[1].header.id.clone();
        let program = fold(&program, &[add_trace_link(a.clone(), b.clone(), TraceKind::FunctionToProgramElement)]);
        let chain = trace_chain(&program, &a);
        assert_eq!(chain.links.len(), 1);
        assert_eq!(chain.links[0].to_id, b);
    }
}
