"""🛑️ Builds fleet-status-stop-stage: the fleet-status test refuses to run when the state of its temporary folders would lie outside of them. Usage: python3 -I fleet-status-stop-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/fleet-status-stop-stage/');p='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts'
if os.path.isdir(S): shutil.rmtree(S)
o=open(R+p,encoding='utf8').read();t=o
def one(a,b):
    global t
    assert t.count(a)==1,(a,t.count(a));t=t.replace(a,b)
one('import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";','import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";')
one('import {dirname,join} from "node:path";\n','import {dirname,join,sep} from "node:path";\nimport * as machineState from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";\n')
one('\nconst oracle=join(import.meta.dir,"🐍️.py")','''
/** 🛑️ Where the machine state of a temporary folder of this file would be written outside of that folder, by the environment alone and without touching a store; `undefined` when it stays inside. On 26 December 2026 this file emptied the live anchor of a cache partition that way, so it then fails before its first write. */
const strayStateV1=(root:string):string|undefined=>{
 const {MACHINE_STATE_PROTOCOL_V1:protocol,machineSharedRootV1,machineStateDirectoryV1}=machineState,foreign=(machineState as {machineForeignRootV1?:(root:string)=>boolean}).machineForeignRootV1;
 for(const prefix of protocol.shared.prefixes){const shared=machineSharedRootV1(root,[prefix]);if(shared!==root)return join(shared,prefix);}
 const declared=machineStateDirectoryV1();
 if(declared===undefined||foreign?.(root)===true)return undefined;
 let real=declared;try{real=realpathSync(declared);}catch{}
 return root.startsWith(real+sep)?undefined:declared;
};
const strayState=strayStateV1(join(realpathSync(tmpdir()),"fleet-status"));
if(strayState!==undefined)throw Error(`This test would write to ${strayState}, outside its temporary folder, and refuses to run; start it with SEMIO_MACHINE_STATE_DIRECTORY and SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT unset. / Dieser Test würde nach ${strayState} schreiben, außerhalb seines temporären Ordners, und läuft nicht; ohne SEMIO_MACHINE_STATE_DIRECTORY und SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT starten.`);

const oracle=join(import.meta.dir,"🐍️.py")''')
h=hashlib.sha256(o.encode()).hexdigest();os.makedirs(S+'base');os.makedirs(os.path.dirname(S+'tree/'+p));open(S+'base/'+h,'w',encoding='utf8').write(o);open(S+'tree/'+p,'w',encoding='utf8').write(t)
json.dump({"version":1,"id":"fleet-status-stop-stage","lane":"agent","title":"The fleet-status test refuses to run when it would write outside its temporary folder","after":[],"bases":{p:h},"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print('built')
