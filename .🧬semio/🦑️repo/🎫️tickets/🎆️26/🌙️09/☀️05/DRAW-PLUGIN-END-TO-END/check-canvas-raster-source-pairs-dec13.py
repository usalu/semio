"""🧪 Exercise borrowed Canvas spans through the actual strict grammar and original effect."""
from pathlib import Path
from hashlib import sha256
import json, sqlite3, subprocess, sys

ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
cache=Path('.cache/b/r/m/u/l/p43afb/debug/build').resolve()
guards={ticket/'canvas-record-span-cursor-dec13.rs':'431ee79c018869f76994eff8f6c36fb07c24864d5a9d96a3cd0a573c11b86e8c',Path('🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs'):'126f9b60c5e52779afc4d8a786589fcb310d1a43d0965a6d1ebb78bd1a085e4d'}
for path,digest in guards.items(): assert sha256(path.read_bytes()).hexdigest()==digest,path
from zipfile import ZipFile

cases=json.loads((ticket/"canvas-record-sequence-cases-dec13.json").read_text())
def strict_object(pairs):
    result={}
    for key,value in pairs:
        if key in result: raise ValueError(f"duplicate {key}")
        result[key]=value
    return result

decoder=json.JSONDecoder(object_pairs_hook=strict_object)
def records(packed,content):
    if not packed: return decoder.decode(content)
    result=[]
    while content := content.lstrip():
        record,length=decoder.raw_decode(content)
        result.append(record)
        content=content[length:]
    return result

with sqlite3.connect(':memory:') as db:
    for packed,text,expected,final in cases:
        try: decoded=records(packed,text)
        except ValueError:
            assert final!="complete",text
            continue
        assert final=="complete",text
        normalized=json.dumps(decoded,ensure_ascii=False)
        found=[row[0] for row in db.execute("SELECT json_extract(value,'$.id') FROM json_each(?)",(normalized,))]
        assert found==expected,text
    print(f"Python and SQLite {sqlite3.sqlite_version} verified complete ordered records and strict Python refused malformed input",flush=True)

with ZipFile(generated/"wgpu-canvas-immutable-record-sequence-dec13.zip") as stage:
    grammar=stage.read(next(n for n in stage.namelist() if n.endswith("🧮️canvas-record-grammar/🦀️.rs"))).decode()
    sequence=stage.read(next(n for n in stage.namelist() if n.endswith("📚️canvas-record-sequence/🦀️.rs"))).decode()
with ZipFile(generated/"wgpu-canvas-raster-source-pairs-dec13.zip") as stage:
    cursor=stage.read(next(n for n in stage.namelist() if n.endswith("🧮️canvas-layer-records/🦀️.rs"))).decode()
    pair=stage.read(next(n for n in stage.namelist() if n.endswith("🖼️canvas-raster-sources/🦀️.rs"))).decode()
native=(ticket/"check-canvas-borrowed-grammar-dec13.rs").read_text()
native=native[:native.index("#[test]")]
native=native.replace("use bridge::{CanvasBorrowedRecordGrammar, CanvasRecordGrammarStep};\n","")
native=native.replace("use canvas_record_cursor::{CanvasRecordCursor, CanvasRecordLayout, CanvasRecordStep};",
    "use canvas_layer_records::CanvasRecordLayout;")
native=native.replace("use semio_framework_value::{RetainedWorkPoll,retirement::controlled::ControlledRetirement};",
    "use semio_framework_value::RetainedWorkPoll;")
rows=[]
for packed,text,ids,final in cases:
    layout="SnapshotPage" if packed else "LayerArray"
    rows.append(f'(CanvasRecordLayout::{layout},{json.dumps(text,ensure_ascii=False)},&{json.dumps(ids,ensure_ascii=False)},{json.dumps(final)})')
fixtures="const SEQUENCES: &[(CanvasRecordLayout,&str,&[&str],&str)] = &[ "+",\n".join(rows)+" ];"
source="mod canvas_layer_records {\n"+cursor+"\n}\n"
source+="mod canvas_record_grammar {\n"+grammar+"\n}\nmod sequence {\n"+sequence+"\n}\n"
source+=native+"\n"+fixtures+"\n"+(ticket/"check-canvas-record-sequence-dec13.rs").read_text()
source+="\nmod raster_pair {\n"+pair+"\n}\n"+(ticket/"check-canvas-raster-source-pairs-dec13.rs").read_text()
paths=[]
for d in sorted(cache.glob('*/*/out')):
    if d.is_dir(): paths+=['-L','dependency='+str(d)]
for name,h in [('job','f407eafd877c74fe'),('value','c2fd20ac28986b25'),('value-native-owned','60f3ce116c20ef50'),('pack-json','e52503d150e39288')]:
    crate='semio_framework_'+name.replace('-','_')
    for suffix in ('.rmeta','.rlib'):
        f=cache/('semio-framework-'+name)/h/'out'/('lib'+crate+'-'+h+suffix)
        paths+=['--extern',crate+'='+str(f)]
for extension in (".rmeta",".rlib"):
    library=cache/"serde_json/f02f1cc8e28e2438/out"/("libserde_json-f02f1cc8e28e2438"+extension)
    paths+=["--extern","serde_json="+str(library)]
binary=generated/('canvas-raster-pairs.exe' if sys.platform=='win32' else 'canvas-raster-pairs')
response=generated/'canvas-raster-pairs.rsp'
try:
    response.write_text('\n'.join(paths)+'\n')
    with ZipFile(generated/"wgpu-canvas-immutable-record-sequence-dec13.zip") as stage:
        rust_parts=[stage.read(path).decode() for path in stage.namelist() if path.endswith(".rs")]
    parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(rust_parts))
    subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],
        input=parsed,text=True,check=True)

    subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2024','--test','-A','dead_code','@'+str(response),'-','-o',str(binary)],input=source,text=True,check=True)
    subprocess.run([str(binary.resolve()),'--nocapture'],check=True)
finally:
    binary.unlink(missing_ok=True)
    response.unlink(missing_ok=True)
print('Native harness SHA-256',sha256(source.encode()).hexdigest())
