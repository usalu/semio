"""🧪 Run real selector fixture and denial at every compiler state."""
from pathlib import Path
import hashlib,os,subprocess,zipfile
root=Path.cwd();ticket=Path(__file__).resolve().parent;g=ticket/'🗑️generated';out=g/'credited-compiler-proof';out.mkdir(parents=True,exist_ok=True)
with zipfile.ZipFile(g/'draw-credited-compiler-dec12.zip') as z:
 for n in z.namelist():
  if '/🧭️raster-scope/' in n: dst=out/'🧭️raster-scope'/n.rsplit('/',1)[1]
  elif n.endswith('/🖼️visible-raster-roots.rs'): dst=out/'selector.rs'
  else:continue
  dst.parent.mkdir(parents=True,exist_ok=True);dst.write_bytes(z.read(n))
setup=(ticket/'check-draw-trace-selector-dec12.py').read_text();adapter=setup.split("adapter=r'''",1)[1].split("'''.replace",1)[0].replace('SELECTOR',str(out/'selector.rs'))
old=(ticket/'test-draw-trace-mounted-selector-dec12.py').read_text();test=old.split("test=r'''",1)[1].split("'''.replace",1)[0]
fixture=root/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json';test=test.replace('FIXTURE',str(fixture))
needle='''   let (result,_)=turn.with_effect(|effect|compiler.step(&mut scratch,&doc,&mut roster,effect)).unwrap().unwrap();'''
inject='''   let (denied,_)=turn.with_effect(|effect|{let before=effect.performed_work();let mut zero=effect.nested_within(RetainedCloneGrant{maximum_items:0,..grant()},1_000_000);let result=compiler.step(&mut scratch,&doc,&mut roster,&mut zero).unwrap();assert_eq!(result.1,RetainedCloneProgress::default());assert_eq!(effect.performed_work()-before,0);}).unwrap().unwrap();
   let (denied,_)=turn.with_effect(|effect|{let before=effect.performed_work();let mut zero=effect.nested_within(grant(),0);let result=compiler.step(&mut scratch,&doc,&mut roster,&mut zero).unwrap();assert_eq!(result.1,RetainedCloneProgress::default());assert_eq!(effect.performed_work()-before,0);}).unwrap().unwrap();
'''
assert test.count(needle)==2
low="""   let (low,_)=turn.with_effect(|effect|{let before=effect.performed_work();let mut limited=effect.nested_within(grant(),1);let result=compiler.step(&mut scratch,&doc,&mut roster,&mut limited).unwrap();assert!(result.1.fits(grant()));assert!(effect.performed_work()-before<=1);result}).unwrap().unwrap();
   if low.0 { DONE }
"""
pos=test.index(needle);test=test[:pos]+inject+low.replace('DONE','done_at=Some(at+1);break;')+test[pos:]
pos=test.index(needle,pos+len(inject)+len(low));test=test[:pos]+inject+low.replace('DONE','break;')+test[pos:]
extra=r'''
 #[test]
 fn empty_scope_funds_phase_changes_and_closes(){
  let entries:Vec<Value>=serde_json::from_str(include_str!("FIXTURE")).unwrap();let mut doc=entries[0]["document"].clone();doc["layers"]=json!([]);doc["assets"]=json!({});let doc:DrawingSnapshot=serde_json::from_value(doc).unwrap();
  let pump=OriginalRetirementPump::new();let mut turn=pump.turn(1_000_000,u64::MAX,||Some(0),grant()).unwrap();let mut compiler=ScopeCompiler::default();let mut scratch=ScopeScratch::default();let mut roster=SelectedRasterScope::default();let mut done=false;
  for _ in 0..10000{let(result,_)=turn.with_effect(|e|compiler.step(&mut scratch,&doc,&mut roster,e)).unwrap().unwrap();let(d,_)=result.unwrap();if d{done=true;break}}assert!(done);assert_eq!(roster.nodes.len(),0);retire(&mut turn,scratch);retire(&mut turn,roster);
 }
'''.replace('FIXTURE',str(fixture))
test=test[:test.rfind('}')] + extra + test[test.rfind('}'):]
with (out/'selector.rs').open('a') as f:f.write(test)
lines=(g/'trace-selector-check/deps.rsp').read_text().splitlines();args=[]
for i,line in enumerate(lines):
 if line=='-L':args+=['-L',lines[i+1]]
 elif line=='--extern':
  entry=lines[i+1];args+=['--extern',entry,'--extern',entry.replace('.rmeta','.rlib')]
dep=root/'.cache/b/r/m/u/l/p43afb/debug/build/serde_json/f02f1cc8e28e2438/out/libserde_json-f02f1cc8e28e2438.rmeta';args+=['--extern','serde_json='+str(dep),'--extern','serde_json='+str(dep.with_suffix('.rlib'))];(out/'deps.rsp').write_text('\n'.join(args)+'\n')
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';binary=out/'proof'
subprocess.run([str(rust),'--edition=2024','--test','-A','warnings','-C','debuginfo=0','-o',str(binary),'@'+str(out/'deps.rsp'),'-'],input=adapter,text=True,check=True,env={**os.environ,'TMPDIR':str(out)})
print('test source sha256',hashlib.sha256(test.encode()).hexdigest(),flush=True);subprocess.run([str(binary),'--nocapture'],check=True)
