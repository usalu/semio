from pathlib import Path
from difflib import unified_diff
from hashlib import sha256
root = Path(__file__).resolve().parents[7]
p = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
files = {}
def get(path):
    path = str(path)
    if path not in files:
        text = (root / path).read_text()
        files[path] = [text, text]
    return files[path][1]
def put(path, text): files[str(path)][1] = text
def rep(text, old, new, count=1):
    assert text.count(old) == count, (old, text.count(old), count)
    return text.replace(old, new)

def trait(path):
    s=get(path)
    needle="    /// 🎫️ A decoded command"
    method="""    /// 🔎️ Declares an attached, read-only Window config input for this command.
    fn retained_typed_reference_window_config_target<'a>(_verb: &str, _command: &'a Self::Command, _view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        Ok(None)
    }

"""
    put(path,rep(s,needle,method+needle))
trait(p / "📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs")
trait(p / "📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs")
path=p / "📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs"
s=get(path)
needle="    fn command_admitted(command: &Self::Command"
s=rep(s,needle,"""    fn retained_typed_reference_window_config_target<'a>(verb: &str, command: &'a Self::Command, view: Option<&'a ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        E::retained_typed_reference_window_config_target(verb, command, view)
    }
"""+needle)
put(path,s)
path=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs")
s=get(path)
needle="impl ArtifactEditor for BimModelApp {"
s=rep(s,needle,needle+"""
    fn retained_typed_reference_window_config_target<'a>(verb: &str, _command: &'a Self::Command, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        let Some(view) = view else { return Ok(None) };
        if crate::editor::bim::chrome::addressed_kind(view) != Some(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID) || semio_s_artifact_bim_model_kit::editor::bim::utilities::active(view) != "viewport" || !semio_s_artifact_bim_model_gestures::editor::bim::gestures::POINTER_COMMAND_IDS.contains(&verb) { return Ok(None); }
        let kind = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID;
        Ok(view.recent_window_of_kind(kind).map(|window| (window.id.as_str(), kind)))
    }
""")
put(path,s)
path=p / "👷️job/🦀️.rs"
s=get(path)
s=rep(s,'    pub window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,','    pub window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,\n    pub reference_window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,')
s=rep(s,'children_digest, (None, None))','children_digest, (None, None, None))')
s=rep(s,'0, 0, 0, (None, snapshot))','0, 0, 0, (None, snapshot, None))')
s=rep(s,'0, 0, 0, (snapshot, None))','0, 0, 0, (snapshot, None, None))')
put(path,s)
path=p / "📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs"
s=get(path)
s=rep(s,'    pub window_config: Option<WindowConfigSnapshot>,','    pub window_config: Option<WindowConfigSnapshot>,\n    pub reference_window_config: Option<WindowConfigSnapshot>,',2)
s=rep(s,'windows: (Option<&WindowConfigSnapshot>, Option<&WindowTransientSnapshot>),','windows: (Option<&WindowConfigSnapshot>, Option<&WindowTransientSnapshot>, Option<&WindowConfigSnapshot>),')
s=rep(s,'let (window_config, window_transient) = windows;', 'let (window_config, window_transient, reference_window_config) = windows;')
needle='    digest = extend(digest, [u8::from(window_transient.is_some())]);'
insert="""    digest = extend(digest, [u8::from(reference_window_config.is_some())]);
    if let Some(window) = reference_window_config {
        for value in [window.window_id(), window.window_kind_id()] {
            digest = extend(digest, (value.len() as u64).to_le_bytes());
            digest = extend(digest, value.bytes());
        }
        digest = extend(digest, window.generation().to_le_bytes());
        digest = extend(digest, window.revision());
    }
"""
s=rep(s,needle,insert+needle)
s=rep(s,'{ children, draft, transient, window_config, window_transient } = snapshots;', '{ children, draft, transient, window_config, window_transient, reference_window_config } = snapshots;')
s=rep(s,'(window_config.as_ref(), window_transient.as_ref()));','(window_config.as_ref(), window_transient.as_ref(), reference_window_config.as_ref()));')
s=rep(s,'            window_config,\n            window_transient,','            window_config,\n            window_transient,\n            reference_window_config,')
s=rep(s,'children,draft,transient,window_config,window_transient,source_capture_started:_','children,draft,transient,window_config,window_transient,reference_window_config,source_capture_started:_')
s=rep(s,'window_config,window_transient,provisional,gesture,refused_reads:', 'window_config,window_transient,reference_window_config,provisional,gesture,refused_reads:')
put(path,s)
path=p / "📜️declaration/🧩️app/🛬️lifted/📸️fields/🦀️.rs"
s=get(path)
s=rep(s,'pub window_config:Option<WindowConfigSnapshot>,pub window_transient:', 'pub window_config:Option<WindowConfigSnapshot>,pub reference_window_config:Option<WindowConfigSnapshot>,pub window_transient:')
put(path,s)
path=p / "🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs"
s=get(path)
needle='    /// 📸️ The roots one typed command runs against'
method="""    /// 🔎️ Captures a separately declared read-only Window under the same caller metadata.
    pub async fn capture_reference_window_config_authority(&mut self, command: &A::Command, meta: &ActionMeta) -> Result<Option<semio_plugin_window_config::WindowConfigAuthority>, Fault> {
        let view = meta.view_state.as_deref();
        let verb = A::command_id(command).await;
        let Some((id, kind)) = A::retained_typed_reference_window_config_target(verb, command, view)? else { return Ok(None) };
        let view = view.ok_or_else(|| plugin_sdk_fault("reference Window requires its original ViewModel roster"))?;
        let window = view.window_instances.iter().find(|window| window.id == id).ok_or_else(|| plugin_sdk_fault("reference Window is absent from its roster"))?;
        if window.window_kind_id != kind { return Err(plugin_sdk_fault("reference Window has the wrong kind")); }
        let target = view.scope_window_instance(id).ok_or_else(|| plugin_sdk_fault("reference Window could not be scoped"))?;
        self.stores.window_config_store.capture(Some(&target)).await?.map(Some).ok_or_else(|| plugin_sdk_fault("reference Window has no registered owner"))
    }

"""
s=rep(s,needle,method+needle)
s=rep(s,'        let window_config_authority = self.capture_window_config_authority(command, meta).await?;','        let window_config_authority = self.capture_window_config_authority(command, meta).await?;\n        let reference_window_config_authority = self.capture_reference_window_config_authority(command, meta).await?;')
s=rep(s,'            window_config_authority,\n            window_transient_authority,','            window_config_authority,\n            reference_window_config_authority,\n            window_transient_authority,',2)
s=rep(s,'|| !same_config(context.window_config.as_ref(), window_config_authority.as_ref().map(|authority| &authority.snapshot))','|| !same_config(context.window_config.as_ref(), window_config_authority.as_ref().map(|authority| &authority.snapshot))\n                || !same_config(context.reference_window_config.as_ref(), reference_window_config_authority.as_ref().map(|authority| &authority.snapshot))')
needle='                    window_config: window_config_authority.as_ref().map(|authority| authority.snapshot.try_duplicate()).transpose().map_err(|error| error.into_fault())?,'
s=rep(s,needle,needle+'\n                    reference_window_config: reference_window_config_authority.as_ref().map(|authority| authority.snapshot.try_duplicate()).transpose().map_err(|error| error.into_fault())?,')
needle='                window_config_authority,'
s=rep(s,needle,needle+'\n                reference_window_config_authority,')
put(path,s)
path=p / "🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs"
s=get(path)
s=rep(s,'        let window_config = roots.window_config_authority.as_ref().map(|authority| &authority.snapshot);','        let window_config = roots.window_config_authority.as_ref().map(|authority| &authority.snapshot);\n        let reference_window_config = roots.reference_window_config_authority.as_ref().map(|authority| &authority.snapshot);')
s=rep(s,'(window_config, window_transient),','(window_config, window_transient, reference_window_config),')
s=rep(s,'|| context.window_config.as_ref().map(|window| window.authority()) != window_config.map(|window| window.authority())','|| context.window_config.as_ref().map(|window| window.authority()) != window_config.map(|window| window.authority())\n                || context.reference_window_config.as_ref().map(|window| window.authority()) != reference_window_config.map(|window| window.authority())')
needle='                    window_config, window_transient,'
s=rep(s,needle,'                    window_config, window_transient, reference_window_config: reference_window_config.map(|snapshot| snapshot.try_duplicate()).transpose().map_err(FaultFrom::into_fault)?,')
put(path,s)
path=p / "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs"
s=get(path)
needle='''        let ready = match self.tools.advance_latest_wins_admission_unit'''
insert="""        if !pending.closing {
            let before=cx.retained_progress();
            let ensured=match pending.metadata() {
                Ok(metadata)=>{
                    let view=metadata.view_state.as_deref();
                    let target=match (pending.command.as_ref(),pending.admission.as_ref()) {
                        (Some(command),Some(admission))=>A::retained_typed_reference_window_config_target(&admission.verb,command.as_ref(),view).map_err(semio_framework_job::OriginalTurnFailure::from),
                        _=>Ok(None),
                    };
                    match target { Ok(Some((id,kind)))=>self.stores.window_config_store.ensure_for_target(view,id,kind,cx), Ok(None)=>Ok(true), Err(error)=>Err(error) }
                },
                Err(error)=>Err(error.into()),
            };
            match ensured {
                Ok(true) if cx.retained_progress()==before=>{},
                Ok(_)=>{self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return Ok(());},
                Err(error)=>{self.tools.latest_wins_commands.insert_admitted(operation_id,pending);return Err(error.into());},
            }
        }
"""
s=rep(s,needle,insert+needle)
put(path,s)
path=p / "🧵️retained-command/🔄️full-operation/🦀️.rs"
s=get(path)
s=rep(s,'    pub window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,','    pub window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,\n    pub reference_window_config_authority: Option<semio_plugin_window_config::WindowConfigAuthority>,')
s=s.replace('self.window_config_authority.is_none()&&self.window_transient_authority.is_none()','self.window_config_authority.is_none()&&self.reference_window_config_authority.is_none()&&self.window_transient_authority.is_none()')
s=s.replace('self.window_config_authority.is_some()||self.window_transient_authority.is_some()','self.window_config_authority.is_some()||self.reference_window_config_authority.is_some()||self.window_transient_authority.is_some()')
needle='            if self.window_config_authority.is_some() { return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.window_config_authority); }'
s=rep(s,needle,needle+'\n            if self.reference_window_config_authority.is_some() { return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.reference_window_config_authority); }')
needle='                    else if self.window_config_authority.is_some(){store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.window_config_authority,&mut self.publication_retirement,effect)}'
s=rep(s,needle,needle+'\n                    else if self.reference_window_config_authority.is_some(){store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.reference_window_config_authority,&mut self.publication_retirement,effect)}')
s=rep(s,'            && self.window_config_authority.is_none()\n','            && self.window_config_authority.is_none()\n            && self.reference_window_config_authority.is_none()\n')
put(path,s)
path=p / "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
s=get(path)
needle='        let outlives_document_edit ='
insert="""        let stale_reference_window_config = mounted.reference_window_config_authority.as_ref().is_some_and(|authority| {
            self.stores.window_config_store.borrow(&authority.window_kind_id, &authority.window_id)
                .is_none_or(|live| !authority.matches_committed(&live))
        });
"""
s=rep(s,needle,insert+needle)
s=rep(s,'let rebasable = !stale_window_config &&','let rebasable = !stale_window_config && !stale_reference_window_config &&')
s=rep(s,') || stale_window_config {',') || stale_window_config || stale_reference_window_config {')
s=rep(s,'let message = if stale_window_config {','let message = if stale_window_config || stale_reference_window_config {')
put(path,s)
for path in [p / "🧵️retained-command/🔄️full-operation/📥️emission/🦀️.rs",p / "🧵️retained-command/🪟️mounted/♻️frontier/🦀️.rs",p / "🧪️tests/♻️publication-retirement-authority/🦀️.rs"]:
    s=get(path)
    count=s.count('window_config_authority:None,')
    if count: s=s.replace('window_config_authority:None,','window_config_authority:None,reference_window_config_authority:None,')
    count2=s.count('window_config_authority: None,')
    if count2: s=s.replace('window_config_authority: None,','window_config_authority: None, reference_window_config_authority: None,')
    assert count+count2 > 0, path
    put(path,s)
path=p / "🪟️window/🎚️config/🎟️capture/🧪️tests/🦀️.rs"
s=get(path)
s+="""
/// 🪟️ Two distinct window captures keep independent authorities through cancellation and paid closure.
#[test]
fn original_window_reference_does_not_replace_addressed_authority() {
 type O=crate::original_genesis_tests::Owner;
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:16*1024*1024,maximum_release_bytes:16*1024*1024,maximum_depth:4096};
 for cut in [0,1,7,usize::MAX] {
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(224),Generation(9),RetainedCloneGrant{maximum_items:1<<30,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,..grant},default_now_us,u64::MAX,1<<28);
  caller.retain_dispatch().unwrap();let mut decoder=caller.admitted_decoder();
  let mut registry=WindowConfigOwnerRegistry::new(protocol::ActorId("two-windows".into()));registry.register::<O>().unwrap();
  let mut view=semio_framework::ViewModel::new(semio_framework::Locale::En,semio_framework::Terminology::Native);
  view.window_id=Some("sheet".into());view.window_instances=["sheet","plan"].map(|id|semio_framework::ViewWindowInstance{id:id.into(),window_kind_id:O::WINDOW_KIND_ID.into()}).to_vec();
  let setup=crate::original_genesis_tests::grant();
  for index in 0..262144 { if turn(&mut caller,&mut decoder,setup,|cx|registry.ensure_for_roster(Some(&view),cx)){break}assert!(index<262143); }
  let setup_capture=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.max(OriginalWindowConfigCapture::birth_demands().copy_bytes),..setup};
  let mut captures=[None,None];let mut authorities=[None,None];
  for slot in 0..2 {
   for index in 0..262144 {if turn(&mut caller,&mut decoder,setup_capture,|cx|OriginalWindowConfigCapture::admit(cx,&mut captures[slot])){break}assert!(index<262143);}
   for index in 0..262144 {
    if slot==1 && index==cut {caller.cancel().cancel_now();break}
    let target=if slot==0 {None}else{Some(("plan",O::WINDOW_KIND_ID))};
    if turn(&mut caller,&mut decoder,grant,|cx|captures[slot].as_mut().unwrap().advance_target(&mut registry,Some(&view),target,cx)) {
     for index in 0..262144 {if turn(&mut caller,&mut decoder,grant,|cx|captures[slot].as_mut().unwrap().take_into(&mut authorities[slot],cx)){break}assert!(index<262143);}
     break
    }
    assert!(index<262143);
   }
  }
  assert_eq!(authorities[0].as_ref().map(|authority|authority.window_id.as_str()),Some("sheet"));
  if cut==usize::MAX {assert_eq!(authorities[1].as_ref().map(|authority|authority.window_id.as_str()),Some("plan"));}
  for owner in &mut authorities {
   let mut close=semio_framework_value::retained_clone::RetainedCloneClose::default();
   for index in 0..262144 {if owner.is_none()&&close.is_empty(){break}turn(&mut caller,&mut decoder,grant,|cx|cx.with_original_retirement(|cx|{let demand=close.next_owner_demands::<WindowConfigAuthority>(owner.is_some(),&None,4096)?;close_original_effect_step(cx,demand,|effect|if close.is_empty(){let begin=close.begin_granted(&mut *owner,effect);RetirementPollExit::settle(effect,begin.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into))}else{close.step_granted(4096,effect)})?;Ok(())}));assert!(index<262143);}
  }
  for capture in &mut captures {if let Some(source)=capture.as_mut(){for index in 0..262144 {if source.terminal_is_empty(){break}turn(&mut caller,&mut decoder,grant,|cx|cx.with_original_retirement(|cx|source.close_step(cx)));assert!(index<262143);}}}
  drop(captures);
  for index in 0..262144 {if registry.terminal_is_empty(){break}turn(&mut caller,&mut decoder,grant,|cx|cx.with_original_retirement(|cx|registry.close_step_context(grant,cx).map(|_|()).map_err(|failure|failure.into())));assert!(index<262143);}
  drop(registry);
  for _ in 0..262144 {if decoder.terminal_is_empty(){break}caller.refreshed_turn(setup,|cx|cx.with_original_retirement(|cx|decoder.close_on_source(cx))).unwrap();}
  assert!(decoder.terminal_is_empty());caller.retire(setup);
 }
}
"""
put(path,s)
patch=[]
for path,(before,after) in files.items():
    patch.extend(unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+path,tofile="b/"+path))
Path(__file__).with_name("bim-reference-authority.patch").write_text("".join(patch))
Path(__file__).with_name("bim-reference-authority-pins.md").write_text("# Reference authority source pins\n\n"+"\n".join("- "+path+": "+sha256(before.encode()).hexdigest()+" -> "+sha256(after.encode()).hexdigest() for path,(before,after) in files.items())+"\n")
