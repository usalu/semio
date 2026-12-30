"""🦀️ Builds `cargo-jobs-publish-nothing-stage`: a cargo gate runs on the machine's stored tools like the other jobs, and no gate job starts a reinstall of the machine's `repo`. Sits after `test-jobs-start-no-publication-stage`, whose folder it only reads. Usage: python3 -I cargo-jobs-publish-nothing-stage.py"""
import hashlib,json,os,shutil
H='/Users/ueli/.local/share/semio/';ID='cargo-jobs-publish-nothing-stage';S=H+ID+'/';FIRST='test-jobs-start-no-publication-stage'
C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(H+FIRST+'/tree/'+p,'rb').read();bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)

edit(C+'👷️worker/🟦️.ts',
('env:cargo?environment:{...environment,[sealed.promotion.stored.environment]:built.directory},','env:{...environment,[sealed.promotion.stored.environment]:built.directory,[reinstall.optOut]:reinstall.optOutValue},'),
('import sealed from "../../../../🏛️sealed/🔣️.json" with {type:"json"};\n','import sealed from "../../../../🏛️sealed/🔣️.json" with {type:"json"};\nimport reinstall from "../../../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};\n'))

J=C+'🧪️tests/🗃️stored-job/'
old=json.load(open(H+FIRST+'/tree/'+J+'🔣️.json',encoding='utf8'))
new=json.dumps({"variable":old["variable"],"reinstall":"SEMIO_REPO_SELF_REINSTALL","jobs":[
 {"job":"typecheck","stored":"folder","reinstall":"off"},{"job":"tests","stored":"folder","reinstall":"off"},{"job":"cargo","stored":"folder","reinstall":"off"},{"job":"test-file","stored":"checkout","reinstall":None}]},indent=1)+'\n'
edit(J+'🔣️.json',(open(H+FIRST+'/tree/'+J+'🔣️.json',encoding='utf8').read(),new))
edit(J+'🐍️.py',
('''"""🗃️ Independent Python oracle of `🔣️.json`: which job of a worker runs on stored tools and for which root: every test and type check, for the folder it runs in; a cargo gate is left as it is. Usage: python3 -I 🐍️.py"""''',
 '''"""🗃️ Independent Python oracle of `🔣️.json`: every job of a worker runs on stored tools for the folder it runs in (a gate its overlay, a test file the checkout), and a gate, which runs code that is not landed, also starts no reinstall. Usage: python3 -I 🐍️.py"""'''),
('''ROOT={"typecheck":"/overlay/w","tests":"/overlay/w","test-file":"/checkout"}
print(json.dumps([ROOT.get(row["job"]) for row in F["jobs"]]))''','''GATES=("typecheck","tests","cargo")
print(json.dumps([["folder" if row["job"] in GATES else "checkout","off" if row["job"] in GATES else None] for row in F["jobs"]]))'''))

edit(C+'🧪️tests/🟦️.ts',
('the one that takes the stored tools, a cargo gate does not",','the one that takes the stored tools, and a gate starts no reinstall",'),
('as {variable:string;jobs:{job:string;stored:string|null}[]};','as {variable:string;reinstall:string;jobs:{job:string;stored:"folder"|"checkout";reinstall:string|null}[]};'),
(''' const got:(string|null)[]=[];
 for(const row of fixture.jobs){
  const run=await make(row.job==="cargo"?directory:"/overlay/w").begin(bytes[row.job]!,signal,async()=>new Uint8Array());
  if(run.kind!=="run")throw Error(row.job+": "+run.message);
  got.push(run.env[fixture.variable]??null);run.dispose();
 }
 expect(got).toEqual(fixture.jobs.map(row=>row.stored));''',''' const got:[string|undefined,string|null][]=[];
 for(const row of fixture.jobs){
  const folder=row.job==="cargo"?directory:"/overlay/w",run=await make(folder).begin(bytes[row.job]!,signal,async()=>new Uint8Array());
  if(run.kind!=="run")throw Error(row.job+": "+run.message);
  const named=run.env[fixture.variable];
  got.push([named===folder?"folder":named==="/checkout"?"checkout":named,run.env[fixture.reinstall]??null]);run.dispose();
 }
 expect(got).toEqual(fixture.jobs.map(row=>[row.stored,row.reinstall]));'''))
json.dump({"version":1,"id":ID,"lane":"agent","title":"A cargo job publishes no tools and no job reinstalls repo","after":[FIRST],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
