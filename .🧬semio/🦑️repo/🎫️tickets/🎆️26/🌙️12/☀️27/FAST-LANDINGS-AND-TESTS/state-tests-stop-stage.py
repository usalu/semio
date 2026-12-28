"""🛑️ Builds state-tests-stop-stage: four tests refuse to run when their machine state would lie outside of their temporary folder, through one shared helper. Usage: python3 -I state-tests-stop-stage.py"""
import hashlib,json,os,re,shutil
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/state-tests-stop-stage/');P='🧰️framework/🔨️modules/🏃️process/';L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/'
H=P+'🧪️testing/🏖️sandbox/🛑️stray/🟦️.ts';SAND=P+'🧪️testing/🏖️sandbox/🧪️tests/🟦️.ts';FLEET=L+'🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts'
FIT=L+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧪️tests/host-independent-fit.test.ts';LOCK=L+'🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts';CUST=L+'🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts'
if os.path.isdir(S): shutil.rmtree(S)
new={};bases={}
def edit(p,pairs):
    o=open(R+p,encoding='utf8').read();t=o
    for a,b in pairs:
        assert t.count(a)==1,(p[-40:],a[:60],t.count(a));t=t.replace(a,b)
    h=hashlib.sha256(o.encode()).hexdigest();bases[p]=h;new[p]=t;os.makedirs(S+'base',exist_ok=True);open(S+'base/'+h,'w',encoding='utf8').write(o)
def rel(p): r=os.path.relpath(H,os.path.dirname(p));return r if r.startswith('.') else './'+r
new[H]='''import {realpathSync} from "node:fs";
import {join,resolve,sep} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1,machinePathV1} from "../../../🏗️build/🏠️machine-state/🟦️.ts";

/** 🛑️ Where the machine state of a temporary folder made in `parent` would be written outside of that folder, by the environment alone and without touching a store; `undefined` when it stays inside. `placed` names further places the environment gives a store of the test. @see ../../../🏗️build/🏠️machine-state/🟦️.ts */
export function strayTestStateV1(parent:string,placed:readonly (string|undefined)[]=[]):string|undefined{
 let real=resolve(parent);try{real=realpathSync(real);}catch{}
 const root=join(real,"own"),places=[...MACHINE_STATE_PROTOCOL_V1.shared.prefixes,".cache/f"].map(prefix=>machinePathV1(root,...prefix.split("/")));
 return placed.find(place=>place!==undefined)??places.find(place=>!place.startsWith(root+sep));
}

/** 🚫️ Ends a test file before its first write when {@link strayTestStateV1} finds such a place. On 26 December 2026 a test emptied the live anchor of a cache partition that way. */
export function requireOwnTestStateV1(...input:Parameters<typeof strayTestStateV1>):void{
 const stray=strayTestStateV1(...input);
 if(stray!==undefined)throw Error(`This test would write to ${stray}, outside its temporary folder, and refuses to run; start it with SEMIO_MACHINE_STATE_DIRECTORY and SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT unset. / Dieser Test würde nach ${stray} schreiben, außerhalb seines temporären Ordners, und läuft nicht; ohne SEMIO_MACHINE_STATE_DIRECTORY und SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT starten.`);
}
'''
f=open(R+FLEET,encoding='utf8').read();a=f.index('/** 🛑️ Where the machine state');b=f.index('const oracle=join(import.meta.dir')
edit(FLEET,[(f[a:b],'requireOwnTestStateV1(tmpdir());\n\n'),('import * as machineState from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\n',f'import {{requireOwnTestStateV1}} from "{rel(FLEET)}";\n')])
rest=new[FLEET].split('\nrequireOwnTestStateV1',1)[1]
for word in ('realpathSync','sep'):
    if not re.search(r'\b'+word+r'\b',rest): new[FLEET]=re.sub(r'(import \{[^}\n]*?),'+word+r'\b',r'\1',new[FLEET],count=1)
edit(FIT,[('import cases from "./host-independent-fit.json" with {type:"json"};\n',f'import cases from "./host-independent-fit.json" with {{type:"json"}};\nimport {{requireOwnTestStateV1}} from "{rel(FIT)}";\n\nrequireOwnTestStateV1(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());\n')])
place=L+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/📍️placement.ts'
edit(LOCK,[('\nconst signal=new AbortController().signal;\n',f'import{{rustPartitionPlacementV1}}from"{os.path.relpath(place,os.path.dirname(LOCK))}";\nimport{{requireOwnTestStateV1}}from"{rel(LOCK)}";\n\nrequireOwnTestStateV1(tmpdir(),[rustPartitionPlacementV1()]);\nconst signal=new AbortController().signal;\n'),('import rows from "./🔣️.json" with {type:"json"};\n','import table from "./🔣️.json" with {type:"json"};\n'),('\ntest("only a declared operation with a checkout workspace asks','\nconst rows:readonly Readonly<{name:string;receipt:string;results:readonly Readonly<{status:number|null;stderr?:string;write?:boolean}>[];expected:string;routes:string[]}>[]=table;\n\ntest("only a declared operation with a checkout workspace asks'),(' expect(result.kind).toBe(row.expected);',' expect<string>(result.kind).toBe(row.expected);')])
edit(CUST,[('import fixture from "./🔣️.json";\n',f'import fixture from "./🔣️.json";\nimport {{requireOwnTestStateV1}} from "{rel(CUST)}";\n\nrequireOwnTestStateV1(process.env.SEMIO_TEST_ARTIFACT_DIR??".");\n')])
FIX=P+'🧪️testing/🏖️sandbox/🧪️tests/🧫️fixtures/🛑️stray.json'
live={"SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT":"/live","SEMIO_WORKSPACE_ROOT":"/scratch/tmp/own"};state=lambda v:{"SEMIO_MACHINE_STATE_DIRECTORY":v}
rows=[("nothing declared",{},[],None),("the live root of a snapshot",live,[],"/live/.cache/b/"),("a declared state directory elsewhere",state("/live/.cache"),[],"/live/.cache/"),("both",{**live,**state("/live/.cache")},[],"/live/.cache/b/"),("a state directory around the temporary folder",state("/scratch"),[],None),("a state directory that only shares the spelling",state("/scratch/tm"),[],"/scratch/tm/"),("a relative declaration",state("cache"),[],None),("a store placed by name",{},[None,"/live/rust"],"/live/rust")]
new[FIX]=json.dumps({"parent":"/scratch/tmp","cases":[{"name":n,"environment":e,"placed":q,"stray":s} for n,e,q,s in rows]},ensure_ascii=False,indent=1)+'\n'
edit(SAND,[('import reclaim from "./🧫️fixtures/♻️reclaim.json" with { type: "json" };\n','import reclaim from "./🧫️fixtures/♻️reclaim.json" with { type: "json" };\nimport stray from "./🧫️fixtures/🛑️stray.json" with { type: "json" };\nimport { requireOwnTestStateV1, strayTestStateV1 } from "../🛑️stray/🟦️.ts";\n'),('\ndescribe("protocol and corpus", () => {\n','''
describe.skipIf(process.platform === "win32")("machine state of a test", () => {
  for (const row of stray.cases) test(row.name, () => {
    const names = ["SEMIO_MACHINE_STATE_DIRECTORY", "SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT", "SEMIO_WORKSPACE_ROOT", "REPO_ROOT"], saved = names.map(name => process.env[name]), put = (values: readonly (string | undefined)[]) => names.forEach((name, index) => { const value = values[index]; if (value === undefined) delete process.env[name]; else process.env[name] = value; });
    put(names.map(name => (row.environment as Record<string, string>)[name]));
    try {
      const placed = row.placed.map(place => place ?? undefined), found = strayTestStateV1(stray.parent, placed), run = () => requireOwnTestStateV1(stray.parent, placed);
      if (row.stray === null) { expect(found).toBeUndefined(); expect(run).not.toThrow(); return; }
      expect(found?.startsWith(row.stray)).toBe(true);
      expect(run).toThrow(`This test would write to ${found}`);
      expect(run).toThrow(`Dieser Test würde nach ${found} schreiben`);
    } finally { put(saved); }
  });
});

describe("protocol and corpus", () => {
''')])
bases[H]=None;bases[FIX]=None
for p,t in new.items(): os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
json.dump({"version":1,"id":"state-tests-stop-stage","lane":"agent","title":"Four tests refuse to run when they would write outside their temporary folder","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print('built',len(new))
