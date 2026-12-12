from pathlib import Path
import difflib,hashlib,json
r=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc')
t=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated')
t.mkdir(exist_ok=True)
changes={}
def edit(sub,old,new):
 p=r/sub
 s=changes.get(p,p.read_text())
 n=s.count(old)
 if n!=1: raise ValueError(f'{p}: expected one anchor, found {n}: {old[:80]}')
 changes[p]=s.replace(old,new,1)
c='🧾️context/🦀️.rs'
edit(c,'    pub elements: BTreeMap<String, u64>,','    pub elements: BTreeMap<String, u64>,\n    pub authored_guids: BTreeMap<String, String>,\n    pub identity_errors: Vec<String>,')
edit(c,'''        self.ifc.rooted(entity, id, &Self::label(name, id), "", args)
    }

    /// 📝️''','''        let product = self.ifc.rooted(entity, id, &Self::label(name, id), "", args);
        self.record_authored(id, entity, id);
        product
    }

    /// 🧩️ Writes a derived component without recording an authored product.
    pub fn generated_product(&mut self, entity: &str, id: &str, name: &str, placement: u64, shape: Option<u64>, tail: Vec<V>) -> u64 {
        let mut args = vec![unset(), rf(placement), shape.map_or(unset(), rf), Self::tag(id)];
        args.extend(tail);
        self.ifc.rooted(entity, id, &Self::label(name, id), "", args)
    }

    /// 🪪️ Records the GlobalId of an actually emitted authored root.
    pub fn record_authored(&mut self, id: &str, entity: &str, key: &str) {
        let guid = writer::global_id(&format!("{entity}:{key}"));
        if self.links.authored_guids.insert(id.to_string(), guid).is_some() {
            self.links.identity_errors.push(format!("duplicate authored IFC product: {id}"));
        }
    }

    /// 📝️''')
for sub,old in [('🛝️ramps/🦀️.rs','x.product(entity, &key,'),('🛝️ramps/🦀️.rs','x.product("IFCRAILING", &format!("{id}:railing"),'),('🪟️curtain/🦀️.rs','x.product(entity, &key,'),('🪜️circulation/🦀️.rs','x.product(class, &format!("{id}:{part}"),'),('🪜️circulation/🦀️.rs','x.product("IFCSTAIRFLIGHT", &format!("{id}:flight{index}"),'),('⬜️horizontal/🦀️.rs','x.product("IFCSLAB", &part_id,')]: edit(sub,old,old.replace('x.product(', 'x.generated_product('))
edit('🏰️walls/🦀️.rs','let void = x.product("IFCOPENINGELEMENT", id, &row.name, placement, Some(shape), tail);','let void = x.generated_product("IFCOPENINGELEMENT", id, &row.name, placement, Some(shape), tail);')
edit('🏰️walls/🦀️.rs','''        OpeningKind::Void { .. } => {
            x.links.elements.insert(id.to_string(), void);''','''        OpeningKind::Void { .. } => {
            x.record_authored(id, "IFCOPENINGELEMENT", id);
            x.links.elements.insert(id.to_string(), void);''')
edit('🧷️wall-sweeps/🦀️.rs','''        let member = x.ifc.rooted("IFCMEMBER", &key, &Export::label(&row.name, id), "", tail);
        x.contain''','''        let member = x.ifc.rooted("IFCMEMBER", &key, &Export::label(&row.name, id), "", tail);
        if index == 0 { x.record_authored(id, "IFCMEMBER", &key); }
        x.contain''')
edit('🏠️spaces/🦀️.rs','''        let entity = x.ifc.rooted("IFCSPACE", id, &row.number, &row.usage, args);
        x.links.elements''','''        let entity = x.ifc.rooted("IFCSPACE", id, &row.number, &row.usage, args);
        x.record_authored(id, "IFCSPACE", id);
        x.links.elements''')
edit('🏘️zoning/🦀️.rs','''        x.links.elements.insert(id.clone(), entity);
        x.links.authoring.push((entity, vec![("Id", label(id)), ("Category", label(&zone.category))''','''        x.record_authored(id, if members.is_empty() && x.by(true, false) { "IFCPROXY" } else { "IFCZONE" }, id);
        x.links.elements.insert(id.clone(), entity);
        x.links.authoring.push((entity, vec![("Id", label(id)), ("Category", label(&zone.category))''')
m='🦀️.rs'
edit(m,'/// 🏗️ The Part-21 document of `model` in `schema` from its inference, plus a note per item that could not be written.', '''/// 📦️ IFC bytes and authored products emitted by that same export.
pub struct IfcExportArtifact {
    pub bytes: Vec<u8>,
    pub authored_guids: BTreeMap<String, String>,
    pub notes: Vec<String>,
}

/// 🏗️ Exports one IFC file together with its actual emitted authored products.
pub fn inferred_to_artifact(schema: Schema, model: &ModelSnapshot, inferred: &ModelInference) -> Result<IfcExportArtifact, String> {
    let mut export = Export::new(schema, model, inferred);
    for (_, stage) in STAGES { stage(&mut export); }
    if !export.links.identity_errors.is_empty() { return Err(export.links.identity_errors.join("; ")); }
    let authored_guids = std::mem::take(&mut export.links.authored_guids);
    let (document, notes) = finish(export, model);
    Ok(IfcExportArtifact { bytes: encode(schema, document)?, authored_guids, notes })
}

/// 🏗️ The Part-21 document of `model` in `schema` from its inference, plus a note per item that could not be written.''')
for variant in ['Ifc2x3','Ifc4']:
 old=f'''    let (document, notes) = model_to_part21(Schema::{variant}, model)?;
    Ok((encode(Schema::{variant}, document)?, notes))'''
 new=f'''    let artifact = instance::probe::<IFC_FIELDS, _>(None, model, |inferred| inferred_to_artifact(Schema::{variant}, model, inferred)).map_err(|error| error.to_string())??;
    Ok((artifact.bytes, artifact.notes))'''
 edit(m,old,new)
patch=[];hashes={}
for p,new in changes.items():
 old=p.read_text();hashes[str(p)]={'pre':hashlib.sha256(old.encode()).hexdigest(),'post':hashlib.sha256(new.encode()).hexdigest()}
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p)))
(t/'ifc-artifact-registry-draft.patch').write_text(''.join(patch))
(t/'ifc-artifact-registry-hashes.json').write_text(json.dumps(hashes,indent=2,ensure_ascii=False)+'\n')
print('changed',len(changes),'patch',t/'ifc-artifact-registry-draft.patch')
