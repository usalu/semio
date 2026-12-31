"""🧪️ Builds land-dry-stage on live's repo land: `--dry-run` of checkout and delete changes nothing in the stage folder and says so (the fix of 21 December from g1-m03, placed by hand into today's text)."""
import hashlib,json,os
R="/Users/ueli/Documents/semio/";P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/";D=os.path.expanduser("~/.local/share/semio/land-dry-stage/");B={}
def put(p,*pairs):
    t=old=open(R+P+p,encoding="utf8").read()
    for a,b,n in pairs:assert t.count(a)==n,(p,t.count(a),a[:70]);t=t.replace(a,b)
    w(p,t);B[P+p]=hashlib.sha256(old.encode()).hexdigest()
def w(p,t):q=D+"tree/"+P+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t)
put("🟦️.ts",
 ("cwd:string=process.cwd(),limits:LandPolicyV1=rules):Readonly<{stage:LandStageV1;rows:","cwd:string=process.cwd(),limits:LandPolicyV1=rules,dry=false):Readonly<{stage:LandStageV1;rows:",1),
 ("Files already staged keep their edits and their first base. */","Files already staged keep their edits and their first base. `dry` answers the same and writes nothing. */",1),
 ("export function landDeleteV1(root:string,directory:string,paths:readonly string[],cwd:string=process.cwd(),limits:LandPolicyV1=rules):LandStageV1{","export function landDeleteV1(root:string,directory:string,paths:readonly string[],cwd:string=process.cwd(),limits:LandPolicyV1=rules,dry=false):LandStageV1{",1),
 ("the base is remembered and the staged copy dropped. */","the base is remembered and the staged copy dropped. `dry` answers the same and writes and removes nothing. */",1),
 ('   if(stage.objects===undefined&&!existsSync(join(directory,"tree",path)))','   if(!dry&&stage.objects===undefined&&!existsSync(join(directory,"tree",path)))',1),
 ('   if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),bytes);\n   rows.push','   if(!dry&&!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),bytes);\n   rows.push',1),
 ('  if(!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),live);\n  if(objects!==undefined)delete objects[path];\n  else rmSync(','  if(!dry&&!existsSync(join(directory,"base",sha)))writeAtomic(join(directory,"base",sha),live);\n  if(objects!==undefined)delete objects[path];\n  else if(!dry)rmSync(',1))
q=D+"tree/"+P+"🟦️.ts";t=open(q,encoding="utf8").read();i=t.index("export function landCheckoutV1(");j=t.index("\n}\n",t.index("export function landDeleteV1("));b=t[i:j];a=' writeAtomic(join(directory,"stage.json"),JSON.stringify(next,null,1));';assert b.count(a)==2,b.count(a);open(q,"w",encoding="utf8").write(t[:i]+b.replace(a," if(!dry)"+a[1:])+t[j:])
put("⌨️command/🟦️.ts",
 ('{lane,title:options.title??""},cwd,policy);','{lane,title:options.title??""},cwd,policy,options.dryRun);',1),
 ('}else{landDeleteV1(root,directory,rest.slice(1),cwd,policy);for(const path of rest.slice(1))lines.push(text("checkout.deleted",{path}));}\n   lines.push(text("checkout.done",','}else{landDeleteV1(root,directory,rest.slice(1),cwd,policy,options.dryRun);for(const path of rest.slice(1))lines.push(text("checkout.deleted",{path}));}\n   if(options.dryRun)lines.splice(0,lines.length,...rest.slice(1));\n   lines.push(text(options.dryRun?"checkout.dry":"checkout.done",',1),
 ("JSON.stringify({version:1,directory,paths:rest.slice(1)},null,2)","JSON.stringify({version:1,directory,paths:rest.slice(1),...options.dryRun?{dryRun:true}:{}},null,2)",1))
put("📖️texts/🔣️.json",('    "checkout.done": {\n','    "checkout.dry": {\n      "en": "Dry run: {count} path(s) would be staged in {directory}; nothing was written.",\n      "de": "Probelauf: {count} Pfad(e) würden in {directory} vorbereitet; nichts wurde geschrieben."\n    },\n    "checkout.done": {\n',1))
w("🧪️tests/🫥️dry-stage/🔣️.json",json.dumps({"cases":[{"command":"checkout","path":"lib/b.ts"},{"command":"checkout","path":"lib/a.ts"},{"command":"checkout","path":"lib/new.ts"},{"command":"delete","path":"lib/a.ts"},{"command":"delete","path":"lib/b.ts"}],"words":{"en":"nothing was written","de":"nichts wurde geschrieben"}},ensure_ascii=False,indent=1)+"\n")
w("🧪️tests/🫥️dry-stage/🟦️.test.ts",'''import {expect,test} from "bun:test";
import {execFileSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {runLandCliV1} from "../../⌨️command/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

/** 🐍️ Everything below a folder, read by Python: path, kind and content digest. */
const traces=(directory:string):unknown=>JSON.parse(execFileSync(testPythonV1()??"python3",["-I","-c","import hashlib,json,os,sys\\nr=sys.argv[1]\\nprint(json.dumps(sorted([os.path.relpath(os.path.join(d,n),r),hashlib.sha256(open(os.path.join(d,n),'rb').read()).hexdigest() if n in f else 'folder'] for d,s,f in os.walk(r) for n in s+f)))",directory],{encoding:"utf8",env:{...process.env,PYTHONIOENCODING:"utf-8",PYTHONUTF8:"1"}}));
const put=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};

test("a dry run of checkout and delete changes nothing in the stage folder and says so in both languages, the same command without it does",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"land-dry-stage-"))),live=join(root,"live"),stage=join(root,"stage"),lines:string[]=[];
 const run=(words:readonly string[]):Promise<number>=>{lines.length=0;return runLandCliV1(live,[...words],{},line=>lines.push(line),{directory:live,notice:()=>{}});};
 try{
  put(join(live,"lib/a.ts"),"export const a=1;\\n");put(join(live,"lib/b.ts"),"export const b=1;\\n");
  expect(await run(["checkout",stage,"lib/a.ts"])).toBe(0);
  put(join(stage,"tree/lib/a.ts"),"export const a=2;\\n");
  const before=traces(root);
  for(const [language,words] of Object.entries(corpus.words))for(const row of corpus.cases){
   expect(await run(["--language="+language,"--dry-run",row.command,stage,row.path]),row.command+" "+row.path).toBe(0);
   expect(lines.join("\\n")).toContain(words);expect(traces(root),row.command+" "+row.path).toEqual(before);
  }
  for(const row of corpus.cases.slice(-1)){expect(await run([row.command,stage,row.path])).toBe(0);expect(traces(root)).not.toEqual(before);}
 }finally{rmSync(root,{recursive:true,force:true});}
},30_000);
''')
for p in("🧪️tests/🫥️dry-stage/🔣️.json","🧪️tests/🫥️dry-stage/🟦️.test.ts"):B[P+p]=None
json.dump({"version":1,"id":"land-dry","lane":"agent","title":"A dry run of repo land checkout and delete changes nothing in the stage folder","after":[],"bases":B,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files")
