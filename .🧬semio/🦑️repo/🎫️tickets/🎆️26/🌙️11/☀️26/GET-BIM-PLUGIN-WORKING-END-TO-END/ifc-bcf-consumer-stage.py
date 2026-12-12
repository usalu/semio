from pathlib import Path
import runpy,difflib,hashlib,json
T=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END')
env=runpy.run_path(str(T/'ifc-artifact-owner-stage.py'));changes=env['changes'];r=env['r'];t=env['t'];exact=env['exact']
b=r.parent.parent/'💬️bcf/🦀️.rs'
# The BCF file is a sibling of the IFC export tree.
b=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🦀️.rs')
exact(b,'::ifc::writer::global_id;', '::ifc::writer::authored_global_id;')
exact(b,'    global_id(id)\n','    authored_global_id(id)\n')
anchor='''/// 💬️ The BCF 2.1 container bytes of the issues of `model`.
pub fn export_bcf'''
new='''/// 🧭️ Resolves only identities actually written in the associated IFC export.
pub fn resolver_for_registry(registry: &BTreeMap<String, String>) -> Result<impl Fn(&str) -> Option<String>, String> {
    let mut by_guid = BTreeMap::new();
    for (id, guid) in registry {
        if by_guid.insert(guid.clone(), id.clone()).is_some() {
            return Err(format!("duplicate emitted IFC GlobalId: {guid}"));
        }
    }
    Ok(move |guid: &str| by_guid.get(guid).cloned())
}

/// 🔗️ Encodes issue selections against the identities emitted by the associated IFC export.
pub fn export_bcf_with_registry(model: &ModelSnapshot, registry: &BTreeMap<String, String>) -> Result<Vec<u8>, String> {
    let _resolver = resolver_for_registry(registry)?;
    let mut document = document_of(model);
    for ((_, issue), topic) in model.issues.iter().zip(document.topics.iter_mut()) {
        let lookup = |id: &String| registry.get(id).cloned().ok_or_else(|| format!("IFC export omitted selected product: {id}"));
        let selection = issue.elements.iter().map(&lookup).collect::<Result<Vec<_>, _>>()?;
        let isolate = issue.viewpoint.iter().flat_map(|viewpoint| viewpoint.isolate.iter()).map(&lookup).collect::<Result<Vec<_>, _>>()?;
        if let Some(viewpoint) = topic.viewpoints.first_mut() {
            viewpoint.selection = selection;
            viewpoint.exceptions = isolate;
        }
    }
    write_document(&document)
}

/// 💬️ The BCF 2.1 container bytes of the issues of `model`.
pub fn export_bcf'''
exact(b,anchor,new)
e=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs')
exact(e,'fn issues_output(model: &ModelSnapshot) -> Result<Output, Fault> {\n    let bytes = semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::bcf::export_bcf(model).map_err(|error| failed("bcf", error))?;','fn issues_output(model: &ModelSnapshot, artifact: &IfcExportArtifact) -> Result<Output, Fault> {\n    let bytes = semio_s_artifact_bim_model_io::standards::v1::subsets::any::io::bcf::export_bcf_with_registry(model, &artifact.authored_guids).map_err(|error| failed("bcf", error))?;')
exact(e,'''        "bcf" => return issues_output(model),
        "ifc2x3" | "ifc4" => {''','''        "bcf" | "ifc2x3" | "ifc4" => {''')
exact(e,'''            return artifact_output(&stem, artifact);''','''            return export_artifact_output(format, model, artifact);''')
exact(e,'''        "ifc4" => Some(Schema::Ifc4),''','''        "ifc4" | "bcf" => Some(Schema::Ifc4),''')
anchor='''fn artifact_output(stem: &str, artifact: IfcExportArtifact) -> Result<Output, Fault> {'''
new='''fn export_artifact_output(format: &str, model: &ModelSnapshot, artifact: IfcExportArtifact) -> Result<Output, Fault> {
    if format == "bcf" { return issues_output(model, &artifact); }
    artifact_output(&stem(&model.project.name), artifact)
}

fn artifact_output(stem: &str, artifact: IfcExportArtifact) -> Result<Output, Fault> {'''
exact(e,anchor,new)
exact(e,'Some(artifact) => artifact_output(&stem(&snapshot.project.name), artifact.map_err(|error| failed(format, error))?).map(Advance::Done),','Some(artifact) => export_artifact_output(format, snapshot, artifact.map_err(|error| failed(format, error))?).map(Advance::Done),')
exact(e,'let output = artifact_output(&stem(&snapshot.project.name), artifact.map_err(|error| failed(format, error))?)?;','let output = export_artifact_output(format, snapshot, artifact.map_err(|error| failed(format, error))?)?;')
exact(e,'''        if format == "bcf" {
            if !cx.charge_work_unit() {
                return Ok(ArtifactCommandWorkStep::Pending { stage: "bim-export-encode", preview: ENCODE_PREVIEW });
            }
            let output = issues_output(snapshot)?;
            self.complete = true;
            return Ok(ArtifactCommandWorkStep::Complete(download(output)));
        }
''','')
exact(e,'''    if payload.format == "bcf" {
        return issues_output(doc.snapshot).map(download);
    }
''','')
exact(e, '        let mut cold_refusal = schema.and_then(|_| cold_ifc_refusal(snapshot)).or(self.cold_column_refusal);', '        let mut cold_refusal = if format == "bcf" { Some("BCF requires the complete IFC4 projection of the current model.") } else { schema.and_then(|_| cold_ifc_refusal(snapshot)).or(self.cold_column_refusal) };')

unit=b.parent/'🧪️tests/🔬️unit/🦀️.rs'
s=unit.read_text()
s=s.replace('use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::global_id;', 'use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::authored_global_id;')
s=s.replace('assert_eq!(ifc_guid("w-1"), global_id("w-1"));', 'assert_eq!(ifc_guid("w-1"), authored_global_id("w-1"));')
s += '\nuse semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::{export_bcf_with_registry, resolver_for_registry};\n'
changes[unit]=s+'''
#[test]
fn bcf_registry_rejects_omitted_products_and_round_trips_emitted_products() {
    use std::collections::BTreeMap;
    let model = model();
    let mut ids = BTreeMap::new();
    for issue in model.issues.values() {
        for id in issue.elements.iter().chain(issue.viewpoint.iter().flat_map(|v| v.isolate.iter())) {
            ids.insert(id.clone(), ifc_guid(id));
        }
    }
    assert!(!ids.is_empty());
    assert!(export_bcf_with_registry(&model, &BTreeMap::new()).is_err());
    let bytes = export_bcf_with_registry(&model, &ids).expect("emitted identity");
    let resolve = resolver_for_registry(&ids).expect("unique identities");
    let imported = import_bcf(&bytes, &resolve).expect("BCF round trip");
    assert!(imported.notes.is_empty());
    for issue in model.issues.values() {
        for id in &issue.elements {
            assert!(imported.issues.values().any(|row| row.elements.contains(id)));
        }
    }
}
'''
patch=[];hashes={}
for p,new in changes.items():
 old=p.read_text();hashes[str(p)]={'pre':hashlib.sha256(old.encode()).hexdigest(),'post':hashlib.sha256(new.encode()).hexdigest()}
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p)))
(t/'ifc-bcf-consumer-draft.patch').write_text(''.join(patch))
(t/'ifc-bcf-consumer-hashes.json').write_text(json.dumps(hashes,indent=2,ensure_ascii=False)+'\n')
print('changed',len(changes),'patch',t/'ifc-bcf-consumer-draft.patch')
