"""🚫️ Builds `start-code-stays-on-the-hub-stage`: a stage that changes the start or publication code is never offered to a worker. Page section 15. Usage: python3 -I start-code-stays-on-the-hub-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='start-code-stays-on-the-hub-stage';S=H+ID+'/'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';O=B+'🌐️remote-execution/🚀️offload/';N=O+'🔬️checkout-test/🚫️start-code/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.exists(R+p),p;bases[p]=None;put(p,t)
def edit(p,*pairs):
    b=open(R+p,'rb').read();bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
dumps=lambda v:json.dumps(v,ensure_ascii=False,indent=1)+'\n'

folders=[B+f for f in ['🏛️sealed/','🚪️door/','🌐️remote-execution/👷️worker/','🌐️remote-execution/🛰️sidecar/👷️agent/','🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/','🌐️remote-execution/🚀️offload/🔬️checkout-test/🚫️start-code/','🚉️land/👷️remote-worker/','🚉️land/🪟️overlay/','📥️source/🔏️closure/🍞️bun/','📸️snapshot/🧷️origin/','🧷️format-stamps/🔄️reexec/','⌨️command/🧭️selection/']]
locks=[{"file":B+f,"symbol":s} for f,s in [('🏛️sealed/🚦️trampoline/🟦️.ts','startImplementationV1'),('🏛️sealed/📤️promotion/🟦️.ts','commitStagedSealedV1'),('🏛️sealed/📤️promotion/🟦️.ts','resolveSealedImplementationV1'),('🏛️sealed/🟦️.ts','sealedStoredJobV1'),('🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts','createCheckoutTestsV1'),('🚉️land/👷️remote-worker/🟦️.ts','landWorkerOverlayV1'),('🚉️land/🪟️overlay/🟦️.ts','landBuildOverlayV1'),('🚪️door/📜️script.ts','startImplementationV1')]]
for f in folders:
    if not f.endswith('🚫️start-code/'):assert os.path.isdir(R+f),f
for l in locks:assert l['symbol'] in open(R+l['file'],encoding='utf8').read(),l
walked=[B+f for f in ['🏛️sealed/🚦️trampoline/🟦️.ts','🏛️sealed/📤️promotion/🟦️.ts','🏛️sealed/🔀️partition/📌️retention/🟦️.ts','🚉️land/🪟️overlay/🟦️.ts','🚪️door/📜️script.ts']]
for f in walked:assert os.path.isfile(R+f),f
new(N+'🔣️.json',dumps({"version":1,"walked":walked,"folders":folders,"excluded":["🧪️tests","🧫️fixtures"],"locks":locks,"text":{"en":"This stage changes the code that starts and publishes tools ({path}), so it runs on this machine only and is offered to no worker.","de":"Dieser Stand ändert den Code, der Werkzeuge startet und veröffentlicht ({path}), daher läuft er nur auf diesem Rechner und wird keinem Worker angeboten."}}))
new(N+'🧬️schema/🔣️.json',dumps({"$schema":"http://json-schema.org/draft-07/schema#","$id":"semio:checkout-test-start-code","title":"The code a worker's copy must never bring itself: a changeset that touches it is offered to no worker","type":"object","additionalProperties":False,"required":["version","walked","folders","excluded","locks","text"],"properties":{"version":{"const":1},"walked":{"type":"array","minItems":1,"items":{"type":"string","minLength":1}},"folders":{"type":"array","minItems":1,"items":{"type":"string","pattern":"/$"}},"excluded":{"type":"array","items":{"type":"string","minLength":1}},"locks":{"type":"array","minItems":1,"items":{"type":"object","additionalProperties":False,"required":["file","symbol"],"properties":{"file":{"type":"string","minLength":1},"symbol":{"type":"string","minLength":1}}}},"text":{"type":"object","additionalProperties":False,"required":["en","de"],"properties":{"en":{"type":"string","pattern":"\\{path\\}"},"de":{"type":"string","pattern":"\\{path\\}"}}}}}))
new(N+'🟦️.ts','''import list from "./🔣️.json" with {type:"json"};

/** 🚫️ The paths of a changeset that belong to the code a worker's copy must never bring itself: what starts a job, builds its copy or publishes tools. The imports of the files under `walked` are watched, because in a copy they hold a lock or run before one. The worker's own folders are listed without their imports: there the installed worker's text decides, not the copy's.
 * @see ./🧬️schema/🔣️.json */
export function checkoutTestStartCodeV1(paths:readonly string[]):readonly string[]{
 return paths.filter(path=>list.folders.some(folder=>path.startsWith(folder))&&!path.split("/").some(segment=>list.excluded.includes(segment)));
}

/** 🗣️ The one line a changeset of start code is kept on this machine with. */
export const checkoutTestStartCodeTextV1=(paths:readonly string[]):string=>(["en","de"] as const).map(language=>list.text[language].replace("{path}",paths[0]!.split("/").slice(-3).join("/"))).join(" / ");
''')
C_=B+'🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts'
edit(C_,
('import {offloadQueueWaitMillisecondsV1,type OffloadReasonV1} from "../../📐️policy/🟦️.ts";\n','import {offloadQueueWaitMillisecondsV1,type OffloadReasonV1} from "../../📐️policy/🟦️.ts";\nimport {checkoutTestStartCodeTextV1,checkoutTestStartCodeV1} from "../🚫️start-code/🟦️.ts";\n'),
(' try{\n  const replica=ports.replica??fleetCheckoutReplicaV1(input.root,undefined,undefined,checkoutPollReadV1(input.root,input.environment));\n',
 ' try{\n  const startCode=checkoutTestStartCodeV1(input.overlay?.value.entries.map(row=>row.path)??[]);\n  if(startCode.length)return local("start-code",checkoutTestStartCodeTextV1(startCode));\n  const replica=ports.replica??fleetCheckoutReplicaV1(input.root,undefined,undefined,checkoutPollReadV1(input.root,input.environment));\n'))
edit(O+'📐️policy/🟦️.ts',('|"unreadable-result";','|"unreadable-result"|"start-code";'))
edit(O+'🧬️schema/🔣️.json',('        "unreadable-input",\n','        "unreadable-input",\n        "start-code",\n'))

case={"changesets":[
 {"name":"the trampoline","paths":[B+"🏛️sealed/🚦️trampoline/🟦️.ts"],"kept":True},
 {"name":"a new file of the overlay builder","paths":["a/b.ts",B+"🚉️land/🪟️overlay/🧰️new/🟦️.ts"],"kept":True},
 {"name":"the list itself","paths":[N+"🔣️.json"],"kept":True},
 {"name":"only a test of the start code","paths":[B+"🏛️sealed/🧪️tests/x/🟦️.ts"],"kept":False},
 {"name":"anything else","paths":["🧰️framework/🔨️modules/🖱️ui/x.ts",B+"🚉️land/🔣️.json"],"kept":False},
 {"name":"nothing","paths":[],"kept":False}]}
new(N+'🧪️tests/🔣️.json',dumps(case))
new(N+'🧪️tests/🐍️.py','''"""🚫️ Independent Python oracle of `🔣️.json`: which changesets stay on this machine. Usage: python3 -I 🐍️.py"""
import json,os
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"));L=json.load(open(os.path.join(HERE,"..","🔣️.json"),encoding="utf8"))
def start(path): return path.startswith(tuple(L["folders"])) and not set(L["excluded"])&set(path.split("/"))
print(json.dumps([any(map(start,row["paths"])) for row in F["changesets"]]))
''')
new(N+'🧪️tests/🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {checkoutTestStartCodeV1} from "../🟦️.ts";
import {offloadCheckoutTestV1} from "../../🔌️client/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import list from "../🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const root=join(import.meta.dirname,"../".repeat(11));

test("the changesets that stay on this machine are those of the Python oracle",()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const kept=vectors.changesets.map(row=>checkoutTestStartCodeV1(row.paths).length>0);
 expect(kept).toEqual(vectors.changesets.map(row=>row.kept));
 expect(JSON.parse(run.stdout)).toEqual(kept);
});

test("every folder of the list is there and every lock is still in a listed file",()=>{
 expect(validateJsonSchemaSubset(schema,list,schema as never)).toEqual([]);
 expect(list.folders.filter(folder=>!existsSync(join(root,folder)))).toEqual([]);
 expect(list.locks.filter(lock=>!existsSync(join(root,lock.file))||!readFileSync(join(root,lock.file),"utf8").includes(lock.symbol))).toEqual([]);
 expect(checkoutTestStartCodeV1(list.locks.map(lock=>lock.file))).toEqual(list.locks.map(lock=>lock.file));
});

test("a changeset of start code is handed to no scheduler",async()=>{
 const path=list.locks[0]!.file,outcome=await offloadCheckoutTestV1({root,memoRoot:root,environment:{},file:path,overlay:{value:{entries:[{path,op:"delete",base:"0".repeat(64)}],gate:{kind:"tests",paths:[path]}},bytes:new Map()},budgetSeconds:1,language:"en"});
 expect(outcome).toMatchObject({kind:"local",reason:"start-code",submitted:false});
});
''')
import re
STATIC=re.compile(r'''^[ \t]*(?:import|export)\b(?![ \t]+type\b)(?:[^;'"]*?\bfrom[ \t]*)?[ \t]*["'](\.{1,2}/[^"']+)["']''',re.M)
LAZY=re.compile(r'''(?<!typeof )(?<![.\w])import\([ \t]*["'](\.{1,2}/[^"']+)["'][ \t]*[,)]''')
def imported(f):
    text='\n'.join(line for line in open(R+f,encoding='utf8').read().split('\n') if not line.lstrip().startswith(('*','//','/**')))
    return [os.path.normpath(os.path.join(os.path.dirname(f),s)) for s in STATIC.findall(text)+LAZY.findall(text)]
outside=sorted({f for w in walked for f in imported(w) if f.startswith(B) and f.endswith(('.ts','.tsx','.mjs','.js')) and os.path.isfile(R+f) and not any(f.startswith(x) for x in folders)})
assert len(outside)<=25,len(outside)
new(N+'🧪️tests/🧫️reviewed.json',dumps({"version":1,"files":[f[len(B):] for f in outside]}));print('reviewed',len(outside))
new(N+'🧪️tests/🧭️imports/🐍️.py','''\"\"\"🧭️ Independent Python reading of what the files under `walked` import, statically or by `import()` with a literal path: the build files among them that the list does not cover. Usage: python3 -I 🐍️.py <checkout>\"\"\"
import json,os,re,sys
R=sys.argv[1].rstrip("/")+"/";HERE=os.path.dirname(os.path.abspath(__file__))
L=json.load(open(os.path.join(HERE,"..","..","🔣️.json"),encoding="utf8"));BUILD="'''+B+'''"
STATIC=re.compile(r\"\"\"^[ \\t]*(?:import|export)\\b(?![ \\t]+type\\b)(?:[^;'"]*?\\bfrom[ \\t]*)?[ \\t]*["'](\\.{1,2}/[^"']+)["']\"\"\",re.M)
LAZY=re.compile(r\"\"\"(?<!typeof )(?<![.\\w])import\\([ \\t]*["'](\\.{1,2}/[^"']+)["'][ \\t]*[,)]\"\"\")
found=set()
for walked in L["walked"]:
    text="\\n".join(line for line in open(R+walked,encoding="utf8").read().split("\\n") if not line.lstrip().startswith(("*","//","/**")))
    for specifier in STATIC.findall(text)+LAZY.findall(text):
        file=os.path.normpath(os.path.join(os.path.dirname(walked),specifier)).replace(os.sep,"/")
        if file.startswith(BUILD) and file.endswith((".ts",".tsx",".mjs",".js")) and os.path.isfile(R+file) and not file.startswith(tuple(L["folders"])): found.add(file[len(BUILD):])
print(json.dumps(sorted(found)))
''')
new(N+'🧪️tests/🧭️imports/🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync,statSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import list from "../../🔣️.json" with {type:"json"};
import reviewed from "../🧫️reviewed.json" with {type:"json"};

const root=join(import.meta.dirname,"../".repeat(12)),build="'''+B+'''";
const statics=/^[ \\t]*(?:import|export)\\b(?![ \\t]+type\\b)(?:[^;'"]*?\\bfrom[ \\t]*)?[ \\t]*["'](\\.{1,2}\\/[^"']+)["']/gmu,lazy=/(?<!typeof )(?<![.\\w])import\\([ \\t]*["'](\\.{1,2}\\/[^"']+)["'][ \\t]*[,)]/gu;
const held=(path:string):boolean=>{try{return statSync(join(root,path)).isFile();}catch{return false;}};
const imported=(file:string):string[]=>{
 const text=readFileSync(join(root,file),"utf8").split("\\n").filter(line=>!/^\\s*(?:\\*|\\/\\/|\\/\\*\\*)/u.test(line)).join("\\n");
 return [...text.matchAll(statics),...text.matchAll(lazy)].map(match=>posix.join(dirname(file),match[1]!));
};

test("what the lock files and their entry import is in the list or reviewed, and the reviewed names stay few",()=>{
 const outside=[...new Set(list.walked.flatMap(imported))].filter(file=>file.startsWith(build)&&/\\.(?:ts|tsx|mjs|js)$/u.test(file)&&held(file)&&!list.folders.some(folder=>file.startsWith(folder))).map(file=>file.slice(build.length)).sort();
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py"),root],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect((JSON.parse(run.stdout) as string[]).sort()).toEqual(outside);
 expect({unreviewed:outside.filter(file=>!reviewed.files.includes(file)),gone:reviewed.files.filter(file=>!outside.includes(file))}).toEqual({unreviewed:[],gone:[]});
 expect(reviewed.files.length).toBeLessThanOrEqual(25);
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"A stage of start code is offered to no worker","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
