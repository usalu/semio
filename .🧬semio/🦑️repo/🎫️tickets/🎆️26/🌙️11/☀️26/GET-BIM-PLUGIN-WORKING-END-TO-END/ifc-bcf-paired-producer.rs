/// 📤️ Exports one IFC and BCF pair from one snapshot and one held IFC artifact.
pub struct ModelIntoIfcBcfPair;

impl semio_os_kernel::io::io_mechanism::Serializer<semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot> for ModelIntoIfcBcfPair {
    const INTO: semio_framework_artifact_reference::Dialect = PAIR_DIALECT;
    const FIDELITY: semio_framework::io_schema::IoFidelity = semio_framework::io_schema::IoFidelity::Lossy;

    async fn serialize(model: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, _: &semio_os_kernel::io::io_mechanism::ArchiveChildren, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
        use semio_os_kernel::io::io_mechanism::IoNativeDirection;
        macro_rules! original {
            ($native:expr) => { $native.scoped_stage(|native| serialize_pair_checked(model, |progress| match progress {
                PairProgress::Check | PairProgress::Phase(_) => native.checkpoint(),
                PairProgress::Begin(total) => native.begin_stage(total),
                PairProgress::Complete => native.step(),
            })) };
        }
        match control.direction() {
            IoNativeDirection::Decode => original!(control.decode()?),
            IoNativeDirection::Encode => original!(control.encode()?),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PairPhase { Inference, Ifc, Bcf, Receipt, Archive, Verify, Publish }
enum PairProgress { Check, Begin(usize), Complete, Phase(PairPhase) }

fn serialize_pair_checked(model: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, mut progress: impl FnMut(PairProgress) -> Result<(), semio_framework_value::ValueError>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
    use semio_framework::io_schema::{IoError, IoOutcome, IoPayload};
    use semio_framework_value::{ValueError, ValueRefusalKind};
    use semio_framework_deflate::zip_archive::ZipWriter;
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IFC_FIELDS, STAGES, StagedExport};
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::session::ModelInferenceSession;
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::comments_of;
    let invalid = |message: String| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("ModelIntoIfcBcfPair: {message}")));
    progress(PairProgress::Phase(PairPhase::Inference))?;
    let inferred = ModelInferenceSession::default().probe_checked::<IFC_FIELDS, _>(model, || progress(PairProgress::Check))?.map_err(|error| invalid(error.to_string()))?;
    progress(PairProgress::Phase(PairPhase::Ifc))?;
    let mut writer = StagedExport::new(Schema::Ifc4, model);
    progress(PairProgress::Begin(STAGES.len() + 4))?;
    let artifact = loop {
        progress(PairProgress::Check)?;
        let result = writer.step(model, &inferred).transpose().map_err(&invalid)?;
        progress(PairProgress::Complete)?;
        if let Some(result) = result { break result; }
    };
    progress(PairProgress::Phase(PairPhase::Bcf))?;
    let bcf = artifact.export_bcf(model).map_err(&invalid)?;
    progress(PairProgress::Check)?;
    progress(PairProgress::Complete)?;
    progress(PairProgress::Phase(PairPhase::Receipt))?;
    let mut topics = BTreeMap::new();
    let mut comments = BTreeMap::new();
    for (id, _) in model.issues.iter() {
        progress(PairProgress::Check)?;
        if topics.insert(super::bcf::guid_of(id), id.clone()).is_some() { return Err(invalid("duplicate BCF topic identity".into())); }
        for (comment_id, _) in comments_of(model, id) {
            if comments.insert(super::bcf::guid_of(comment_id), comment_id.to_string()).is_some() { return Err(invalid("duplicate BCF comment identity".into())); }
        }
    }
    let json = |value: &str| semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::String(value.to_owned()));
    let object = |map: &BTreeMap<String, String>| map.iter().map(|(key,value)| format!("{}:{}", json(key), json(value))).collect::<Vec<_>>().join(",");
    let source = semio_framework_pack_json::to_json_string(model);
    let revision = semio_framework_hash::sha256_hex(source.as_bytes());
    let receipt = format!("{{\"version\":1,\"dialect\":\"ifc4\",\"sourceRevision\":{},\"ifc\":{{\"path\":\"model.ifc\",\"sha256\":{},\"bytes\":{}}},\"bcf\":{{\"path\":\"issues.bcfzip\",\"sha256\":{},\"bytes\":{}}},\"authored\":{{{}}},\"topics\":{{{}}},\"comments\":{{{}}}}}", json(&revision), json(&semio_framework_hash::sha256_hex(artifact.bytes())), artifact.bytes().len(), json(&semio_framework_hash::sha256_hex(&bcf)), bcf.len(), object(artifact.authored_guids()), object(&topics), object(&comments));
    progress(PairProgress::Check)?;
    progress(PairProgress::Complete)?;
    progress(PairProgress::Phase(PairPhase::Archive))?;
    let mut archive = ZipWriter::new();
    archive.add("model.ifc", artifact.bytes()).map_err(|error| invalid(error.to_string()))?;
    progress(PairProgress::Check)?;
    archive.add("issues.bcfzip", &bcf).map_err(|error| invalid(error.to_string()))?;
    progress(PairProgress::Check)?;
    archive.add("receipt.json", receipt.as_bytes()).map_err(|error| invalid(error.to_string()))?;
    let bytes = archive.finish().map_err(|error| invalid(error.to_string()))?;
    progress(PairProgress::Complete)?;
    progress(PairProgress::Phase(PairPhase::Verify))?;
    verify_pair(&bytes).map_err(&invalid)?;
    progress(PairProgress::Check)?;
    progress(PairProgress::Complete)?;
    progress(PairProgress::Phase(PairPhase::Publish))?;
    let diagnostics = artifact.notes().iter().map(|message| semio_framework_diagnostic::Diagnostic {
        code: semio_framework_diagnostic::FaultCode::new("bim.ifc.export.skipped"),
        severity: semio_framework_diagnostic::Severity::Warning,
        span: Default::default(), message: message.clone(), expected: None, scope: Default::default(),
    }).collect();
    Ok(IoOutcome { value: IoPayload::Binary(bytes), diagnostics })
}
