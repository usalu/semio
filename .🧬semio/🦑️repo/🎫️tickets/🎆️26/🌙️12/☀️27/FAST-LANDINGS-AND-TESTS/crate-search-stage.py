"""❔️ Builds `crate-search-says-unknown-stage` on `a-run-that-ends-itself-is-not-finished-stage`: when git gives no answer, the hint which crates include a refused Rust file says so instead of naming none. Usage: python3 -I crate-search-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');N='crate-search-says-unknown-stage';S=H+N+'/';AFTER=['a-run-that-ends-itself-is-not-finished-stage'];LAYERS=[H+n+'/tree/' for n in AFTER]+[R]
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/';bases={}
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(next(r for r in LAYERS if os.path.exists(r+p))+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
edit(F+'🟦️.ts',
 ('empty when the checkout is no git work tree or nothing includes it.','empty when nothing includes it, `undefined` when git gave no answer (no work tree, an error, its time limit).'),
 ('export function testFileIncludingCratesV1(root:string,file:string):readonly string[]{','export function testFileIncludingCratesV1(root:string,file:string):readonly string[]|undefined{'),
 ('if(found.status!==0||typeof found.stdout!=="string")return [];','if(found.status===1)return [];\n if(found.status!==0||typeof found.stdout!=="string")return undefined;'),
 ('  if(crates.length===0)throw error;\n','  if(crates===undefined)throw refuseTestFileV1("invalid","runner.cargo-included-unknown",{file});\n  if(crates.length===0)throw error;\n'))
edit(F+'📖️texts/🕳️no-test/🔣️.json',('{\n  "messages": {\n','''{
  "messages": {
    "runner.cargo-included-unknown": {
      "en": "{file}: no crate directory owns this Rust file, and git gave no answer to the question which crates include it; name the test file of the crate that includes it.",
      "de": "{file}: Kein Crate-Ordner besitzt diese Rust-Datei, und git gab keine Antwort auf die Frage, welche Crates sie einbinden; nenne die Testdatei der Crate, die sie einbindet."
    },
'''))
edit(F+'🧪️tests/file-shape-routes.test.ts',
 ('&&crates.length>0)expect(crates).toContain','&&crates!==undefined&&crates.length>0)expect(crates).toContain'),
 ('\ntest("a Rust file included as a #[path] module names its including crates','''
test("a question git did not answer is unknown and never none, and the refusal says so",()=>{
 const live=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT,scratch=mkdtempSync(join(tmpdir(),"no-work-tree-"));delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 try{
  writeFileSync(join(scratch,"x.rs"),"");
  expect(testFileIncludingCratesV1(scratch,"a/x.rs")).toBeUndefined();
  expect(spawnSync("git",["init","-q",scratch]).status).toBe(0);
  expect(testFileIncludingCratesV1(scratch,"a/x.rs")).toEqual([]);
 }finally{if(live!==undefined)process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=live;rmSync(scratch,{recursive:true,force:true});}
},30000);

test("a Rust file included as a #[path] module names its including crates'''))
t=open(S+'tree/'+F+'🧪️tests/file-shape-routes.test.ts',encoding='utf8').read()
import re
for module,names in (('node:fs',('mkdtempSync','rmSync','writeFileSync')),('node:os',('tmpdir',)),('node:path',('join',))):
    m=re.search(r'import \{([^}]*)\} from "'+module+'";',t);have=[x.strip() for x in m[1].split(',')] if m else [];line='import {'+','.join(sorted(set(have)|set(names)))+'} from "'+module+'";'
    t=t.replace(m[0],line,1) if m else line+'\n'+t
put(F+'🧪️tests/file-shape-routes.test.ts',t)
json.dump({"version":1,"id":N,"lane":"agent","title":"A question git did not answer is unknown, never none","after":AFTER,"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
