from pathlib import Path
import subprocess,tempfile,json,sys,hashlib
root=Path(__file__).parent
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs")
live=p.read_text();candidate=live if '--mounted' in sys.argv else (root/'🗑️generated'/'svg-path-bound.rs').read_text()
def piece(s,a,b):
 assert s.count(a)==1 and s.count(b)==1
 return s[s.index(a):s.index(b)]
number=piece(live,'fn number(', 'fn rgb(')
old=(root/'svg-path-bound-direct-baseline.rs').read_text()
assert hashlib.sha256(old.encode()).hexdigest()=='e37b05b5c1b5cfd44cb90884d9a38c621e838706bddc83da7a7c5d34e7f90073'
assert 'fn path_data(segments: &Value, maximum: usize) -> Result<String, Fault>' in candidate
new=piece(candidate,'struct SvgPoint', '/// 🔗️ Wraps').replace('SvgPoint','BoundPoint').replace('fn path_data(', 'fn path_data_bound(')
buffer=piece(candidate,'#[derive(Default)]\nstruct SvgBuffer', '/// 🫥️ The visible words')
assert sum(candidate.count('path_data(&path["segments"], '+limit+')?') for limit in ['maximum','remaining'])==1
assert candidate.count('path_data(&layer["segments"], maximum)?')==1
assert candidate.count('path_data(&Value::Array(glyph_segments(layer)), maximum)?')==1
assert candidate.count('self.next_clip, self.remaining)?')==2
prefix=(root/'svg-path-write-driver.rs').read_text().split('// @ACTUAL@')[0]
prefix=prefix.replace('static BYTES:AtomicUsize=AtomicUsize::new(0);','static BYTES:AtomicUsize=AtomicUsize::new(0);static MAX:AtomicUsize=AtomicUsize::new(0);').replace('BYTES.fetch_add(l.size(),Ordering::Relaxed);','BYTES.fetch_add(l.size(),Ordering::Relaxed);MAX.fetch_max(l.size(),Ordering::Relaxed);').replace('BYTES.fetch_add(n,Ordering::Relaxed);','BYTES.fetch_add(n,Ordering::Relaxed);MAX.fetch_max(n,Ordering::Relaxed);')
stub='''
#[derive(Debug,PartialEq)] struct Fault(&'static str);
enum PdfFault{SvgExportLimit}
fn refuse(_:PdfFault,_:&str)->Fault{Fault("limit")}
fn fault(_:&str)->Fault{Fault("memory")}
'''
def rust(v):
 if v is None:return 'Value::Null'
 if isinstance(v,bool):return 'Value::Bool('+str(v).lower()+')'
 if isinstance(v,(int,float)):return 'Value::Number('+repr(float(v))+')'
 if isinstance(v,str):return 'Value::String('+json.dumps(v,ensure_ascii=False)+')'
 if isinstance(v,list):return 'Value::Array(vec!['+','.join(map(rust,v))+'])'
 if isinstance(v,dict):return 'Value::Object(vec!['+','.join('('+json.dumps(k,ensure_ascii=False)+','+rust(x)+')' for k,x in v.items())+'])'
 raise TypeError(v)
law=json.loads((root/'svg-path-serialization-law.json').read_text())
tests='''
fn pair(x:f64,y:f64)->Value{Value::Array(vec![Value::Number(x),Value::Number(y)])}
fn seg(k:&'static str,x:f64,y:f64,controls:u8)->Value{let mut fields=vec![("kind",Value::String(k)),("to",pair(x,y))];if controls>0{fields.push(("ctrl1",pair(x+1.0,y+2.0)))}if controls>1{fields.push(("ctrl2",pair(x+3.0,y+4.0)))}Value::Object(fields)}
fn main(){
 let fixture=@FIXTURE@;let expected=@EXPECTED@;assert_eq!(path_data(&fixture),expected);assert_eq!(path_data_bound(&fixture,expected.len()).unwrap(),expected);assert_eq!(path_data_bound(&fixture,expected.len()-1).unwrap_err(),Fault("limit"));
 let path=Value::Array(vec![seg("move",5.,5.,0),seg("line",35.,5.,0),seg("quadratic",45.,15.,1),seg("cubic",25.,35.,2),seg("close",0.,0.,0)]);
 let expected=path_data(&path);assert_eq!(path_data_bound(&path,expected.len()).unwrap(),expected);assert_eq!(path_data_bound(&path,expected.len()-1).unwrap_err(),Fault("limit"));assert_eq!(path_data_bound(&path,0).unwrap_err(),Fault("limit"));assert_eq!(path_data_bound(&Value::Null,0).unwrap(),"");
 let large=Value::Array((0..100_000).map(|i|seg("line",i as f64,i as f64,0)).collect());MAX.store(0,Ordering::Relaxed);CALLS.store(0,Ordering::Relaxed);ENABLED.store(true,Ordering::Relaxed);let rejected=path_data_bound(&large,97);ENABLED.store(false,Ordering::Relaxed);assert_eq!(rejected.unwrap_err(),Fault("limit"));let max=MAX.load(Ordering::Relaxed);assert!(max<=97);println!("vector bytes={} exact passes, one-short rejects; large path limit=97 max_alloc={} alloc_calls={}",expected.len(),max,CALLS.load(Ordering::Relaxed));
}
'''
tests=tests.replace('@FIXTURE@',rust(law['segments'])).replace('@EXPECTED@',json.dumps(law['expected']))
with tempfile.TemporaryDirectory(prefix='svg-path-bound-',dir=root/'🗑️generated') as d:
 d=Path(d);source=d/'main.rs';exe=d/'test';source.write_text(prefix+stub+number+old+buffer+new+tests);subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-C','opt-level=2','-A','warnings',str(source),'-o',str(exe)],check=True);subprocess.run([str(exe)],check=True)
 if "--wasi" in sys.argv:
  runner=Path("node_modules/@bytecodealliance/jco/dist/jco.js").resolve(); assert runner.is_file()
  small=d/"wasm.rs"; small.write_text(source.read_text().replace("0..100_000","0..4096"))
  component=d/"probe.wasm"; generated=d/"jco"; generated.mkdir()
  subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-C","opt-level=2","-Awarnings","--target","wasm32-wasip2",str(small),"-o",str(component)],check=True,timeout=60)
  actual=subprocess.check_output(["node",str(runner),"run",str(component),"--jco-dir",str(generated)],text=True,timeout=90)
  assert "exact passes, one-short rejects" in actual and "max_alloc=97" in actual,actual
  print("actual WASI exact and one-short path output plus 4096-segment rejection:",actual.strip())
