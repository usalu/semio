from pathlib import Path
import runpy,difflib,hashlib,json
T=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END')
env=runpy.run_path(str(T/'ifc-bcf-registered-stage.py'));changes=env['changes'];r=env['r'];t=env['t'];exact=env['exact'];m=env['m'];io=env['io']
exact(m,'const IFC_FIELDS: u64 =','pub const IFC_FIELDS: u64 =')
old='''    async fn serialize(from: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, _: &semio_os_kernel::io::io_mechanism::ArchiveChildren, _: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
        let bytes = export_bcf(from).map_err(|message| semio_framework::io_schema::IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message)))?;
        Ok(semio_framework::io_schema::IoOutcome::clean(semio_framework::io_schema::IoPayload::Binary(bytes)))
    }'''
new='''    async fn serialize(from: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, _: &semio_os_kernel::io::io_mechanism::ArchiveChildren, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
        use semio_os_kernel::io::io_mechanism::IoNativeDirection;
        macro_rules! original {
            ($native:expr) => {
                $native.scoped_stage(|native| serialize_bcf_checked(from, |progress| match progress {
                    BcfProgress::Check => native.checkpoint(),
                    BcfProgress::Begin(total) => native.begin_stage(total),
                    BcfProgress::Complete => native.step(),
                }))
            };
        }
        match control.direction() {
            IoNativeDirection::Decode => original!(control.decode()?),
            IoNativeDirection::Encode => original!(control.encode()?),
        }
    }'''
exact(io,old,new)
anchor='//#region 🔖️IoDeclaration'
newhelper='''enum BcfProgress { Check, Begin(usize), Complete }

fn serialize_bcf_checked(model: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, mut progress: impl FnMut(BcfProgress) -> Result<(), semio_framework_value::ValueError>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::session::ModelInferenceSession;
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::Schema;
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IFC_FIELDS, STAGES, StagedExport};
    use semio_framework::io_schema::{IoError, IoOutcome, IoPayload};
    use semio_framework_value::{ValueError, ValueRefusalKind};
    let invalid = |message: String| IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, format!("ModelIntoIfcBackedBcf: {message}")));
    progress(BcfProgress::Check)?;
    let inferred = ModelInferenceSession::default().probe_checked::<IFC_FIELDS, _>(model, || progress(BcfProgress::Check))?
        .map_err(|error| invalid(error.to_string()))?;
    let mut writer = StagedExport::new(Schema::Ifc4, model);
    progress(BcfProgress::Begin(STAGES.len() + 1))?;
    let artifact = loop {
        progress(BcfProgress::Check)?;
        let result = writer.step(model, &inferred).transpose().map_err(&invalid)?;
        progress(BcfProgress::Complete)?;
        if let Some(result) = result { break result; }
    };
    progress(BcfProgress::Check)?;
    let bytes = bcf::export_bcf_with_registry(model, artifact.authored_guids()).map_err(invalid)?;
    progress(BcfProgress::Check)?;
    progress(BcfProgress::Complete)?;
    Ok(IoOutcome::clean(IoPayload::Binary(bytes)))
}

//#region 🔖️IoDeclaration'''
exact(io,anchor,newhelper)
adapter=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/💬️export-bim-1-bcf/🦀️.rs')
exact(adapter,'use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{export_bcf, table_json};','use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::table_json;\n    use semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::export_bcf;')
changes[io] += '''
#[cfg(test)]
mod bcf_control_tests {
    use super::{serialize_bcf_checked, BcfProgress};
    use semio_framework_value::{ValueError, ValueRefusalKind};
    use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::testkit::house;

    #[test]
    fn registered_bcf_checks_cancellation_before_and_between_ifc_stages() {
        let model = house();
        let early = serialize_bcf_checked(&model, |_| Err(ValueError::literal(ValueRefusalKind::Canceled, "canceled")));
        assert!(early.is_err());
        let mut reached_stage = false;
        let mid = serialize_bcf_checked(&model, |progress| match progress {
            BcfProgress::Complete => { reached_stage = true; Err(ValueError::literal(ValueRefusalKind::Canceled, "canceled")) },
            _ => Ok(()),
        });
        assert!(reached_stage);
        assert!(mid.is_err());
    }
}
'''

spatial=r/'🏛️spatial/🦀️.rs'
exact(spatial,'''        let entity = x.ifc.rooted("IFCBUILDINGSTOREY", id, &storey.name, "", vec![opt_text(id), rf(placement), unset(), unset(), en("ELEMENT"), real(elevation)]);
        x.storeys.insert''','''        let entity = x.ifc.rooted_authored("IFCBUILDINGSTOREY", id, &storey.name, "", vec![opt_text(id), rf(placement), unset(), unset(), en("ELEMENT"), real(elevation)]);
        x.record_authored(id, "IFCBUILDINGSTOREY", id);
        x.storeys.insert''')
schema_test=r/'🧪️tests/🔭️schema4/🦀️.rs'
exact(schema_test,'''        assert!(!artifact.authored_guids().contains_key("missing-product"));''','''        assert!(!artifact.authored_guids().contains_key("missing-product"));
        let storey = artifact.authored_guids().get("st-ground").expect("emitted storey identity");
        assert_eq!(storey.as_str(), "2LH4_RD_Ixgw3TL2f_$1Kl");
        let mut with_issue = model.clone();
        with_issue.issues.cold_insert("storey-issue".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::Issue {
            title: "Storey".into(), description: String::new(), status: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::IssueStatus::Open,
            priority: semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::IssuePriority::Normal,
            assignee: String::new(), author: "author".into(), created: "2026-01-01".into(), labels: Vec::new(),
            elements: vec!["st-ground".into()], clash: None, viewpoint: None,
        });
        let bcf = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::export_bcf_with_registry(&with_issue, artifact.authored_guids()).expect("BCF for storey");
        let document = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::read_document(&bcf).expect("BCF document");
        assert!(document.topics.iter().flat_map(|topic| &topic.viewpoints).any(|view| view.selection.contains(storey)));
        let resolve = semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::resolver_for_registry(artifact.authored_guids()).expect("registry");
        assert_eq!(resolve(storey), Some("st-ground".to_string()));''')

v1_cargo=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml')
exact(v1_cargo,'[dev-dependencies]\n','[dev-dependencies]\nsemio-s-artifact-bim-model-ifc = { path = "../../🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/📦️packages/🦀️rust" }\n')

patch=[];hashes={}
for p,new in changes.items():
 old=p.read_text();hashes[str(p)]={'pre':hashlib.sha256(old.encode()).hexdigest(),'post':hashlib.sha256(new.encode()).hexdigest()}
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p)))
(t/'ifc-bcf-controlled-draft.patch').write_text(''.join(patch))
(t/'ifc-bcf-controlled-hashes.json').write_text(json.dumps(hashes,indent=2,ensure_ascii=False)+'\n')
print('changed',len(changes),'patch',t/'ifc-bcf-controlled-draft.patch')
