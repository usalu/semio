from pathlib import Path
import runpy,difflib,hashlib,json
T=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END')
env=runpy.run_path(str(T/'ifc-artifact-registry-stage.py'))
edit=env['edit']; changes=env['changes'];r=env['r'];t=env['t']
def exact(p,old,new):
 s=changes.get(p,p.read_text());n=s.count(old)
 if n!=1: raise ValueError(f'{p}: {n} matches for {old[:100]}')
 changes[p]=s.replace(old,new,1)
w='🧰️writer/🦀️.rs'
edit(w,'/// 🧮️ The derived marker `*`.','/// 🧮️ The derived marker `*`.')
edit(w,'''    pub fn rooted(&mut self, entity: &str, guid_key: &str, name: &str, description: &str, tail: Vec<V>) -> u64 {
        let owner''','''    pub fn rooted(&mut self, entity: &str, guid_key: &str, name: &str, description: &str, tail: Vec<V>) -> u64 {
        self.rooted_guid(entity, global_id(&format!("{entity}:{guid_key}")), name, description, tail)
    }

    /// 🪪️ Writes one authored semantic root in a namespace separate from generated roots.
    pub fn rooted_authored(&mut self, entity: &str, id: &str, name: &str, description: &str, tail: Vec<V>) -> u64 {
        self.rooted_guid(entity, authored_global_id(id), name, description, tail)
    }

    fn rooted_guid(&mut self, entity: &str, guid: String, name: &str, description: &str, tail: Vec<V>) -> u64 {
        let owner''')
edit(w,'text(global_id(&format!("{entity}:{guid_key}"))), owner','text(guid), owner')
edit(w,'//#endregion 🔖️GlobalId','''/// 🪪️ Stable identity of an authored semantic product, independent of IFC entity and dialect.
pub fn authored_global_id(id: &str) -> String {
    global_id(&format!("semantic-product:{id}"))
}
//#endregion 🔖️GlobalId''')
c='🧾️context/🦀️.rs'
edit(c,'let product = self.ifc.rooted(entity, id, &Self::label(name, id), "", args);','let product = self.ifc.rooted_authored(entity, id, &Self::label(name, id), "", args);')
edit(c,'let guid = writer::global_id(&format!("{entity}:{key}"));','let guid = writer::authored_global_id(id);\n        let _ = (entity, key);')
edit('🏰️walls/🦀️.rs','''let void = x.generated_product("IFCOPENINGELEMENT", id, &row.name, placement, Some(shape), tail);''','''let void = if matches!(&row.kind, OpeningKind::Void { .. }) {
        x.product("IFCOPENINGELEMENT", id, &row.name, placement, Some(shape), tail)
    } else {
        x.generated_product("IFCOPENINGELEMENT", id, &row.name, placement, Some(shape), tail)
    };''')
edit('🏰️walls/🦀️.rs','            x.record_authored(id, "IFCOPENINGELEMENT", id);\n','')
edit('🧷️wall-sweeps/🦀️.rs','''        let member = x.ifc.rooted("IFCMEMBER", &key, &Export::label(&row.name, id), "", tail);
        if index == 0 { x.record_authored(id, "IFCMEMBER", &key); }''','''        let member = if index == 0 {
            let member = x.ifc.rooted_authored("IFCMEMBER", id, &Export::label(&row.name, id), "", tail);
            x.record_authored(id, "IFCMEMBER", &key);
            member
        } else {
            x.ifc.rooted("IFCMEMBER", &key, &Export::label(&row.name, id), "", tail)
        };''')
edit('🏠️spaces/🦀️.rs','x.ifc.rooted("IFCSPACE", id, &row.number, &row.usage, args)','x.ifc.rooted_authored("IFCSPACE", id, &row.number, &row.usage, args)')
edit('🏘️zoning/🦀️.rs','group_proxy(x, id, &zone.name, "UnassignedZone")','x.ifc.rooted_authored("IFCPROXY", id, &zone.name, "", vec![text("UnassignedZone"), unset(), unset(), en("GROUP"), opt_text(id)])')
edit('🏘️zoning/🦀️.rs','x.ifc.rooted("IFCZONE", id, &zone.name, "",','x.ifc.rooted_authored("IFCZONE", id, &zone.name, "",')
m='🦀️.rs'
edit(m,'/// 📦️ IFC bytes and authored products emitted by that same export.\npub struct IfcExportArtifact','/// 📦️ IFC bytes and authored products emitted by that same export.\n#[derive(Clone, Debug, PartialEq)]\npub struct IfcExportArtifact')
edit(m,'''    if !export.links.identity_errors.is_empty() { return Err(export.links.identity_errors.join("; ")); }
    let authored_guids = std::mem::take(&mut export.links.authored_guids);
    let (document, notes) = finish(export, model);
    Ok(IfcExportArtifact { bytes: encode(schema, document)?, authored_guids, notes })
}''','''    finish_artifact(export, model)
}

/// 🏁️ Seals the bytes and identity registry from the same completed export.
pub fn finish_artifact(mut export: Export<'_>, model: &ModelSnapshot) -> Result<IfcExportArtifact, String> {
    if !export.links.identity_errors.is_empty() { return Err(export.links.identity_errors.join("; ")); }
    let schema = export.ifc.schema;
    let authored_guids = std::mem::take(&mut export.links.authored_guids);
    let (document, notes) = finish(export, model);
    Ok(IfcExportArtifact { bytes: encode(schema, document)?, authored_guids, notes })
}''')
old='Option<(Part21Document, Vec<String>)>'
p=r/m;s=changes[p];n=s.count(old)
if n!=3:raise ValueError(f'staged return sites {n}')
changes[p]=s.replace(old,'Option<Result<IfcExportArtifact, String>>')
edit(m,'Some(finish(export, model))','Some(finish_artifact(export, model))')
e=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs')
exact(e,'use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{StagedExport, can_emit_cold_column};','use semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::{IfcExportArtifact, StagedExport, can_emit_cold_column};')
exact(e,'    pub encoding: Option<&\'static str>,\n}', '    pub encoding: Option<&\'static str>,\n    pub ifc_artifact: Option<IfcExportArtifact>,\n}')
exact(e,'        encoding: Some(MEDIA_EXPORT_BASE64_ENCODING),\n    })','        encoding: Some(MEDIA_EXPORT_BASE64_ENCODING),\n        ifc_artifact: None,\n    })')
exact(e,'Ok(Output { filename: format!("{stem}.{extension}"), mime_type, data, encoding })','Ok(Output { filename: format!("{stem}.{extension}"), mime_type, data, encoding, ifc_artifact: None })')
exact(e,'''            let (document, _) = semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::inferred_to_part21(schema_of(format).unwrap_or(Schema::Ifc2x3), model, inferred);
            return document_output(format, &stem, document);''','''            let artifact = semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::inferred_to_artifact(schema_of(format).unwrap_or(Schema::Ifc2x3), model, inferred).map_err(|error| failed(format, error))?;
            return artifact_output(&stem, artifact);''')
exact(e,'''fn document_output(format: &str, stem: &str, document: semio_s_artifact_stdio_contract::part21::Part21Document) -> Result<Output, Fault> {
    let bytes = semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::encode(schema_of(format).unwrap_or(Schema::Ifc2x3), document).map_err(|error| failed(format, error))?;
    let (data, encoding) = binary(&bytes);
    Ok(Output { filename: format!("{stem}.ifc"), mime_type: "application/x-step", data, encoding })
}''','''fn artifact_output(stem: &str, artifact: IfcExportArtifact) -> Result<Output, Fault> {
    let (data, encoding) = binary(&artifact.bytes);
    Ok(Output { filename: format!("{stem}.ifc"), mime_type: "application/x-step", data, encoding, ifc_artifact: Some(artifact) })
}''')
exact(e,'Some((document, _)) => document_output(format, &stem(&snapshot.project.name), document).map(Advance::Done),','Some(artifact) => artifact_output(&stem(&snapshot.project.name), artifact.map_err(|error| failed(format, error))?).map(Advance::Done),')
exact(e,'''        if let Some((doc, _)) = writer.step_from_levels(snapshot, |id| self.original_storeys.get(snapshot, id)) {
            self.complete = true;
            return Ok(ArtifactCommandWorkStep::Complete(download(document_output(format, &stem(&snapshot.project.name), doc)?)));
        }''','''        if let Some(artifact) = writer.step_from_levels(snapshot, |id| self.original_storeys.get(snapshot, id)) {
            let output = artifact_output(&stem(&snapshot.project.name), artifact.map_err(|error| failed(format, error))?)?;
            self.complete = true;
            return Ok(ArtifactCommandWorkStep::Complete(download(output)));
        }''')
sheets=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🦀️.rs')
exact(sheets,'mime_type: "image/svg+xml", data: document, encoding: None }','mime_type: "image/svg+xml", data: document, encoding: None, ifc_artifact: None }')
exact(sheets,'Output { filename, mime_type: "application/pdf", data, encoding }','Output { filename, mime_type: "application/pdf", data, encoding, ifc_artifact: None }')

test=r/'🧪️tests/🔭️schema4/🦀️.rs'
exact(test,'''        let (document, notes) = loop {
            steps += 1;
            assert!(staged.fraction() < 1.0);
            if let Some(done) = staged.step(&model, &inferred) {
                break done;
            }
        };
        assert_eq!(steps, STAGES.len());
        assert_eq!((document, notes), inferred_to_part21(schema, &model, &inferred));''','''        let artifact = loop {
            steps += 1;
            assert!(staged.fraction() < 1.0);
            if let Some(done) = staged.step(&model, &inferred) {
                break done.expect("staged artifact");
            }
        };
        assert_eq!(steps, STAGES.len());
        let direct = semio_s_artifact_bim_model_ifc::standards::v1::subsets::any::io::export::ifc::inferred_to_artifact(schema, &model, &inferred).expect("direct artifact");
        assert_eq!(artifact, direct);
        assert!(!artifact.authored_guids.is_empty());
        let text = std::str::from_utf8(&artifact.bytes).expect("IFC is text");
        for guid in artifact.authored_guids.values() {
            assert_eq!(text.matches(&format!("'{guid}'")).count(), 1, "registry GUID appears once in returned IFC");
        }
        assert!(!artifact.authored_guids.contains_key("missing-product"));
        use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{authored_global_id, global_id};
        assert_eq!(authored_global_id("sr-main"), "14GaSEjrNjQ9oO4CQ50FkD");
        assert_eq!(global_id("IFCSTAIRFLIGHT:sr-main:flight0"), "3TyxYvCBjsqOpPdyQlF7pY");
        assert_ne!(authored_global_id("sr-main:flight0"), global_id("IFCSTAIRFLIGHT:sr-main:flight0"));''')
et=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs')
source=et.read_text()
changes[et]=source+'''
#[test]
fn ifc_owner_returns_registry_for_its_exact_output_bytes() {
    let model = demo();
    let inferred = fresh(&model);
    for format in ["ifc2x3", "ifc4"] {
        let output = encode(format, &model, &inferred).expect("IFC output");
        let artifact = output.ifc_artifact.as_ref().expect("IFC artifact");
        assert!(output.encoding.is_none());
        assert_eq!(output.data.as_bytes(), artifact.bytes.as_slice());
        let text = std::str::from_utf8(&artifact.bytes).expect("IFC is text");
        for guid in artifact.authored_guids.values() {
            assert_eq!(text.matches(&format!("'{guid}'")).count(), 1);
        }
    }
}
'''

patch=[];hashes={}
for p,new in changes.items():
 old=p.read_text();hashes[str(p)]={'pre':hashlib.sha256(old.encode()).hexdigest(),'post':hashlib.sha256(new.encode()).hexdigest()}
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p)))
(t/'ifc-artifact-owner-draft.patch').write_text(''.join(patch))
(t/'ifc-artifact-owner-hashes.json').write_text(json.dumps(hashes,indent=2,ensure_ascii=False)+'\n')
print('changed',len(changes),'patch',t/'ifc-artifact-owner-draft.patch')
