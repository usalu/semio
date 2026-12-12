from pathlib import Path
import runpy,difflib,hashlib,json
T=Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END')
env=runpy.run_path(str(T/'ifc-bcf-controlled-stage.py'));changes=env['changes'];r=env['r'];t=env['t'];exact=env['exact']
base=Path('✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any')
schema=base/'🧬️schema/🔣️.json'
old='''          "description": "Ids of the elements the issue concerns. An element that is deleted later stays named here as history."
        },
        "clash": {'''
new='''          "description": "Ids of the elements the issue concerns. An element that is deleted later stays named here as history."
        },
        "external_ifc_selection": {
          "type": "array",
          "uniqueItems": true,
          "items": { "type": "string" },
          "description": "External IFC GlobalIds selected by an imported BCF issue without an authenticated local identity."
        },
        "external_ifc_isolate": {
          "type": "array",
          "uniqueItems": true,
          "items": { "type": "string" },
          "description": "External IFC GlobalIds isolated by an imported BCF issue without an authenticated local identity."
        },
        "clash": {'''
exact(schema,old,new)
entity=base/'🧬️schema/📸️snapshot/🧱️entities/🦀️.rs'
exact(entity,'''    #[value(default)] pub elements: Vec<String>,
    /// Optional: the clash''','''    #[value(default)] pub elements: Vec<String>,
    /// IFC GlobalIds selected without a verified local component identity.
    #[value(default)] pub external_ifc_selection: Vec<String>,
    /// IFC GlobalIds isolated without a verified local component identity.
    #[value(default)] pub external_ifc_isolate: Vec<String>,
    /// Optional: the clash''')
b=base/'🚪️io/💬️bcf/🦀️.rs'
exact(b,'''    let selection: Vec<String> = issue.elements.iter().map(|id| ifc_guid(id)).collect();
    if issue.viewpoint.is_none() && selection.is_empty() {''','''    let mut selection: Vec<String> = issue.elements.iter().map(|id| ifc_guid(id)).collect();
    selection.extend(issue.external_ifc_selection.iter().cloned());
    if issue.viewpoint.is_none() && selection.is_empty() && issue.external_ifc_isolate.is_empty() {''')
exact(b,'''    let isolate: Vec<String> = issue.viewpoint.iter().flat_map(|viewpoint| viewpoint.isolate.iter().map(|id| ifc_guid(id))).collect();''','''    let mut isolate: Vec<String> = issue.viewpoint.iter().flat_map(|viewpoint| viewpoint.isolate.iter().map(|id| ifc_guid(id))).collect();
    isolate.extend(issue.external_ifc_isolate.iter().cloned());''')
exact(b,'''        let selection = issue.elements.iter().map(&lookup).collect::<Result<Vec<_>, _>>()?;
        let isolate = issue.viewpoint.iter().flat_map(|viewpoint| viewpoint.isolate.iter()).map(&lookup).collect::<Result<Vec<_>, _>>()?;''','''        let mut selection = issue.elements.iter().map(&lookup).collect::<Result<Vec<_>, _>>()?;
        let mut isolate = issue.viewpoint.iter().flat_map(|viewpoint| viewpoint.isolate.iter()).map(&lookup).collect::<Result<Vec<_>, _>>()?;
        for guid in &issue.external_ifc_selection { if !selection.contains(guid) { selection.push(guid.clone()); } }
        for guid in &issue.external_ifc_isolate { if !isolate.contains(guid) { isolate.push(guid.clone()); } }''')
exact(b,'''        let mut isolate: Vec<String> = Vec::new();
        let mut camera = None;''','''        let mut isolate: Vec<String> = Vec::new();
        let mut external_ifc_selection: Vec<String> = Vec::new();
        let mut external_ifc_isolate: Vec<String> = Vec::new();
        let mut camera = None;''')
exact(b,'                    None => dropped += 1,','''                    None => { dropped += 1; if !external_ifc_selection.contains(guid) { external_ifc_selection.push(guid.clone()); } },''')
exact(b,'                        None => dropped_isolate += 1,','''                        None => { dropped_isolate += 1; if !external_ifc_isolate.contains(guid) { external_ifc_isolate.push(guid.clone()); } },''')
exact(b,'''                labels,
                elements,
                clash:''','''                labels,
                elements,
                external_ifc_selection,
                external_ifc_isolate,
                clash:''')
exact(b,'selected component(s) name no element of the model and were dropped.','selected component(s) have no local identity; their IFC GlobalIds were retained.')
exact(b,'isolated component(s) name no element of the model and were dropped.','isolated component(s) have no local identity; their IFC GlobalIds were retained.')
patch=[];hashes={}
for p,new in changes.items():
 old=p.read_text();hashes[str(p)]={'pre':hashlib.sha256(old.encode()).hexdigest(),'post':hashlib.sha256(new.encode()).hexdigest()}
 patch.extend(difflib.unified_diff(old.splitlines(keepends=True),new.splitlines(keepends=True),fromfile='a/'+str(p),tofile='b/'+str(p)))
(t/'ifc-bcf-external-incomplete.patch').write_text(''.join(patch))
(t/'ifc-bcf-external-hashes.json').write_text(json.dumps(hashes,indent=2,ensure_ascii=False)+'\n')
print('changed',len(changes),'patch',t/'ifc-bcf-external-incomplete.patch')
