from pathlib import Path
import sys
p=Path(sys.argv[1])
ticket=Path(__file__).parent
files={}
def read(rel):
 path=p/rel
 if path not in files:
  source=path.read_text()
  files[path]=[source,source]
 return path,files[path][1]
def edit(rel,old,new):
 path,s=read(rel)
 assert s.count(old)==1,(rel,old,s.count(old))
 files[path][1]=s.replace(old,new)
fill='🎭️modes/✏️edit/🛠️tools/🪣️fill/'
unit=fill+'🧪️tests/🔬️unit/🦀️.rs'
path,s=read(unit)
a=s.index('    let held = joined_payload(')
b=s.index('\n}',a)
files[path][1]=s[:a]+(ticket/'wfc-grid3d-ordered-parts-test.rs').read_text().rstrip()+s[b:]
t='🫧️transient/'
m=t+'🧬️schema/🧬️mutations/'
leaf=m+'🏁️set-solve/'
edit(t+'🔣️.json','    "payloadJson"\n','    "payloadJson",\n    "pendingJson"\n')
for rel in [t+'🔣️.json',leaf+'🧬️schema/🔣️.json']:
 edit(rel,'''    "payloadJson": {
      "type": "string"
    }''','''    "payloadJson": {
      "type": "string"
    },
    "pendingJson": {
      "type": "string"
    }''')
edit(leaf+'🧬️schema/🔣️.json','    "payloadJson"\n','    "pendingJson"\n')
edit(t+'🦀️.rs','    pub payload_json: String,','    pub payload_json: String,\n    pub pending_json: String,')
edit(m+'🦀️.rs','    pub payload_json: Option<String>,','    pub payload_json: Option<String>,\n    pub pending_json: Option<String>,')
edit(m+'🦀️.rs','{ payload_json: String });','{ payload_json: String, pending_json: String });')
edit(m+'🦀️.rs','{ payload_json });','{ payload_json, pending_json });')
edit(m+'🦀️.rs','        self.payload_json.is_none()','        self.payload_json.is_none() && self.pending_json.is_none()')
edit(m+'🦀️.rs','            payload_json: self.payload_json.as_ref().map(|_|base.payload_json.clone()),','            payload_json: self.payload_json.as_ref().map(|_| base.payload_json.clone()),\n            pending_json: self.pending_json.as_ref().map(|_| base.pending_json.clone()),')
edit(m+'🦀️.rs','        if later.payload_json.is_some(){self.payload_json=later.payload_json;}','        if later.payload_json.is_some() { self.payload_json = later.payload_json; }\n        if later.pending_json.is_some() { self.pending_json = later.pending_json; }')
edit(m+'🦀️.rs','        if let Some(value)=&self.payload_json {next.payload_json.clone_from(value);}','        if let Some(value) = &self.payload_json { next.payload_json.clone_from(value); }\n        if let Some(value) = &self.pending_json { next.pending_json.clone_from(value); }')
edit(leaf+'🦀️.rs','    pub payload_json: String,','    #[value(default, skip_serializing_if = "Option::is_none")]\n    pub payload_json: Option<String>,\n    pub pending_json: String,')
edit(leaf+'🦀️.rs','        vec!["payloadJson".into()]','        if self.payload_json.is_some() { vec!["payloadJson".into(), "pendingJson".into()] } else { vec!["pendingJson".into()] }')
edit(leaf+'🦀️.rs','        let diff = Grid3dTransientDiff { payload_json: (base.payload_json != self.payload_json).then(||self.payload_json.clone()) };','''        let diff = Grid3dTransientDiff {
            payload_json: self.payload_json.as_ref().filter(|value| *value != &base.payload_json).cloned(),
            pending_json: (base.pending_json != self.pending_json).then(|| self.pending_json.clone()),
        };''')
edit(leaf+'🦀️.rs','vec![Self { payload_json: base.payload_json.clone() }.into()]','vec![Self { payload_json: self.payload_json.as_ref().map(|_| base.payload_json.clone()), pending_json: base.pending_json.clone() }.into()]')
path,s=read(leaf+'🦀️.rs')
a=s.index('protocol::retained_set_record!')
files[path][1]=s[:a]+'''protocol::retained_set_record!(SetSolve => Grid3dTransient, Grid3dTransientDiff, Grid3dTransientMutation {
    authored: SetSolve = |leaf| leaf,
    source_work: 1,
    patch: |value: SetSolve| (Grid3dTransientDiff { payload_json: value.payload_json, pending_json: Some(value.pending_json) }, 2),
    patch_work: || Ok(2),
    inverse: |root: Grid3dTransient| (SetSolve { payload_json: Some(root.payload_json), pending_json: root.pending_json }.into(), 3),
    inverse_work: || Ok(3)
});
'''
edit('🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/🦀️.rs','Grid3dTransient { payload_json: String::from_utf8(payload.encode()).unwrap() }','Grid3dTransient { payload_json: String::from_utf8(payload.encode()).unwrap(), ..Default::default() }')
path,s=read(fill+'🦀️.rs')
a=s.index('/// 🧩️ What is held after the part')
b=s.index('//#endregion 🔖️Payload',a)
files[path][1]=s[:a]+(ticket/'wfc-grid3d-ordered-parts.rs').read_text()+s[b:]
edit('🦀️.rs','''        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral { emit, ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient: match input.command { Grid3dEditorCommand::CommitFill { payload_json } => vec![SetSolve { payload_json: fill_tool::joined_payload(input.context.map_or("", |context| context.transient.get().payload_json.as_str()), payload_json) }.into()], _ => Vec::new() }, window_transient: Vec::new() } })''','''        let transient = match input.command {
            Grid3dEditorCommand::CommitFill { payload_json } => {
                let pending = input.context.map_or("", |context| context.transient.get().pending_json.as_str());
                let cells = input.snapshot.width as usize * input.snapshot.height as usize * input.snapshot.depth as usize;
                match fill_tool::admit_completed_part(pending, payload_json, cells) {
                    Some(fill_tool::FillCompletion::Staged(pending_json)) => vec![SetSolve { payload_json: None, pending_json }.into()],
                    Some(fill_tool::FillCompletion::Ready(payload_json)) => vec![SetSolve { payload_json: Some(payload_json), pending_json: String::new() }.into()],
                    None => Vec::new(),
                }
            }
            _ => Vec::new(),
        };
        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::CompleteWithEphemeral {
            emit,
            ephemeral: semio_plugin::EphemeralEmit { presence: Vec::new(), transient, window_transient: Vec::new() },
        })''')
for path,(original,new) in files.items():
 assert path.read_text()==original,(path,"changed during preparation")
 assert len(str(path.resolve()))<=256
if sys.argv[2]=='apply':
 for path,(_,new) in files.items():
  path.write_text(new)
print(len(files),'validated Grid3D source edits',sys.argv[2])
