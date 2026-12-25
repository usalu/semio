//! 🔬️ Architect play app commands — the analytical passes: validation, the analysis kinds, and the
//! report kinds. Analyses retain their current write-only cache; reports exist only as authored records.

pub mod run_validation {
    use crate::editor::architect::config::{snapshot, ArchitectConfig, ArchitectConfigMutation};
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::inferences::validate_plugin;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
    use semio_framework_value_derive::{FromValue, ToValue};

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "run-validation")]
    pub struct RunValidation {}

    pub fn handle(_payload: &RunValidation, doc: &ArtifactView<'_, ProgramSnapshot>, cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        let diagnostics = validate_plugin(doc.snapshot);
        let base_config = cfg.snapshot;
        let mut next = base_config.clone();
        next.last_result_json = semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&diagnostics)));
        Ok(Emit::config(snapshot(base_config, next)))
    }
}

pub mod run_analysis {
    use crate::standards::v1::subsets::any::schema::registers::catalog::RegisterRow;
    use crate::editor::architect::catalog::{analysis_kind_from_str, analysis_record_from};
    use crate::editor::architect::config::{snapshot, ArchitectConfig, ArchitectConfigMutation};
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::mutations as leaves;
    use crate::standards::v1::subsets::any::schema::inferences::run_analysis;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
    use semio_framework_value_derive::{FromValue, ToValue};

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "run-analysis")]
    pub struct RunAnalysis {
        pub analysis_kind: String,
    }

    pub fn handle(payload: &RunAnalysis, doc: &ArtifactView<'_, ProgramSnapshot>, cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        let program = doc.snapshot;
        let kind = analysis_kind_from_str(&payload.analysis_kind).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("architect.analysis-kind-unknown"), format!("runAnalysis has no analysis kind \"{}\"", payload.analysis_kind)))?;
        let result = run_analysis(program, kind);
        let record = analysis_record_from(program, kind, &result);
        let base_config = cfg.snapshot;
        let mut next = base_config.clone();
        let result_json = semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&result)));
        next.last_analysis_json = result_json.clone();
        next.last_result_json = result_json;
        Ok(Emit { artifact_mutations: vec![ProgramMutation::CreateRegisterRow(leaves::create_register_row::CreateRegisterRow { row: RegisterRow::AnalysisRecord(record), index: None })], config_mutations: snapshot(base_config, next), ..Default::default() })
    }
}

pub mod run_report {
    use crate::standards::v1::subsets::any::schema::registers::catalog::RegisterRow;
    use crate::editor::architect::catalog::{report_kind_from_str, report_record_from};
    use crate::editor::architect::config::{ArchitectConfig, ArchitectConfigMutation};
    use crate::editor::architect::modes::edit::windows::report::config;
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::mutations as leaves;
    use crate::standards::v1::subsets::any::schema::inferences::build_report;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
    use semio_framework_value_derive::{FromValue, ToValue};

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "run-report")]
    pub struct RunReport {
        pub report_kind: String,
    }

    pub fn handle(payload: &RunReport, doc: &ArtifactView<'_, ProgramSnapshot>, _cfg: &ConfigView<'_, ArchitectConfig>) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        handle_with_view(payload, doc, None)
    }

    /// 📑️ Creates the authored report and selects it only for the exact invoking Report window.
    pub fn handle_with_view(
        payload: &RunReport,
        doc: &ArtifactView<'_, ProgramSnapshot>,
        view: Option<&ViewModel>,
    ) -> Result<Emit<ProgramMutation, ArchitectConfigMutation>, Fault> {
        let program = doc.snapshot;
        let kind = report_kind_from_str(&payload.report_kind).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("architect.report-kind-unknown"), format!("runReport has no report kind \"{}\"", payload.report_kind)))?;
        let report = build_report(program, kind);
        let record = report_record_from(program, kind, &report);
        let selected_report_id = record.header.id.clone();
        let mut emit = Emit { artifact_mutations: vec![ProgramMutation::CreateRegisterRow(leaves::create_register_row::CreateRegisterRow { row: RegisterRow::ReportRecord(record), index: None })], ..Default::default() };
        if let Some(mutation) = config::addressed_if_report(view, selected_report_id)? {
            emit.window_config_mutations.push(mutation);
        }
        Ok(emit)
    }
}
