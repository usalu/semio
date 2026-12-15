//! 🫧️ WFC 2D app-transient mutation aggregate — one verb, because the solve result is replaced
//! wholesale by whoever last ran the inference.

use super::Grid2dTransient;

#[path = "🏁️set-solve/🦀️.rs"]
mod set_solve;
pub use set_solve::SetSolve;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = Grid2dTransient, diff = Grid2dTransientDiff, schema = "wfc.grid2d.transient", reference = Grid2dTransient, reference_diff = Grid2dTransientDiff, retained)]
pub enum Grid2dTransientMutation {
    #[dsl(key = "set-solve")]
    SetSolve(SetSolve),
}
dsl::original_pack_value_operation_receiving!(Grid2dTransientMutation);






/// 🔺️ Field-sparse diff of [`Grid2dTransient`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Grid2dTransientDiff {
    pub payload_json: Option<String>,
    pub fold_json: Option<String>,
    pub fold_run: Option<u64>,
    pub fold_revision: Option<u64>,
}

protocol::retained_row_patch!(pub retained_fields for Grid2dTransientDiff => Grid2dTransient { payload_json: String, fold_json: String, fold_run: u64, fold_revision: u64 });
protocol::retained_empty_option_patch!(Grid2dTransientDiff { payload_json, fold_json, fold_run, fold_revision });
protocol::retained_patch_diff!(Grid2dTransientDiff => Grid2dTransient);

impl protocol::DiffAlgebra<Grid2dTransient> for Grid2dTransientDiff {
    fn is_empty(&self) -> bool {
        self.payload_json.is_none() && self.fold_json.is_none() && self.fold_run.is_none() && self.fold_revision.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Grid2dTransient> for Grid2dTransientDiff {
    fn inverse(&self, base: &Grid2dTransient) -> Self {
        Self {
            payload_json: self.payload_json.as_ref().map(|_|base.payload_json.clone()),
            fold_json: self.fold_json.as_ref().map(|_|base.fold_json.clone()),
            fold_run: self.fold_run.map(|_|base.fold_run),
            fold_revision: self.fold_revision.map(|_|base.fold_revision),
        }
    }
}

impl protocol::MutationDiff<Grid2dTransient> for Grid2dTransientDiff {}

impl protocol::ColdMutationDiff<Grid2dTransient> for Grid2dTransientDiff {
    fn absorb(&mut self, later: Self) {
        if later.payload_json.is_some(){self.payload_json=later.payload_json;}
        if later.fold_json.is_some(){self.fold_json=later.fold_json;}
        if later.fold_run.is_some(){self.fold_run=later.fold_run;}
        if later.fold_revision.is_some(){self.fold_revision=later.fold_revision;}
    }

    fn apply(&self, unpublished: &mut Grid2dTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value)=&self.payload_json {next.payload_json.clone_from(value);}
        if let Some(value)=&self.fold_json {next.fold_json.clone_from(value);}
        if let Some(value)=self.fold_run {next.fold_run=value;}
        if let Some(value)=self.fold_revision {next.fold_revision=value;}
        *unpublished = next;
        Ok(())
    }
}
//#region 🌉️TestBridge

//#endregion 🌉️TestBridge

impl protocol::OpBinary for Grid2dTransientMutation {
    fn encode_op(&self)->Result<Vec<u8>,protocol::ProtocolError>{dsl::variants_binary::encode_op(self)}
    fn decode_op(bytes:&[u8])->Result<Self,protocol::ProtocolError>{dsl::variants_binary::decode_op(bytes)}
}

impl protocol::OpText for Grid2dTransientMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown operation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(key, _)| key == &keyword).map(|(_, spec)| *spec).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}
