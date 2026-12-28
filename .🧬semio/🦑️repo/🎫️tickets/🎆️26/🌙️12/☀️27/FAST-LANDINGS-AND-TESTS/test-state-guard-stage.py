"""🚧️ Builds test-state-guard-stage: the test preload refuses writes below the live repository state, and the three tests that reached it set their state variables aside. The new files of the guard lie in the stage tree already; this writes the changed live files beside them and stage.json. Usage: python3 -I test-state-guard-stage.py"""
import hashlib,json,os
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/test-state-guard-stage/')
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';B=L+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/';bases={};edits={}
def one(path,a,b,count=1):
    t=edits[path] if path in edits else open(R+path,encoding='utf8').read()
    if path not in edits:
        data=t.encode();h=hashlib.sha256(data).hexdigest();bases[path]=h;os.makedirs(S+'base',exist_ok=True);open(S+'base/'+h,'wb').write(data)
    assert t.count(a)==count,(path,a,t.count(a));edits[path]=t.replace(a,b)

p=B+'🚧️fence/📜️script.ts'
one(p,'/** 🧪️ Test preload: fences the live store of the checkout holding this script, so no test reads or writes the repository\'s own images, caches or leases; private repositories below `.cache/test-sandbox` stay open. */','/** 🧪️ Test preload: refuses every write below the live repository state (`🟨️.mjs`) and fences the live store of the checkout holding this script, so no test reads or writes the repository\'s own images, caches or leases; private repositories below `.cache/test-sandbox` stay open. */')
one(p,'import {fenceRepositoryStoreV1} from "./🟦️.ts";\n','import {fenceRepositoryStoreV1} from "./🟦️.ts";\nimport {guardLiveStateV1} from "./🟨️.mjs";\n')
one(p,'if(checkout!==null)fenceRepositoryStoreV1(checkout);','guardLiveStateV1(checkout===null?[]:[checkout]);\nif(checkout!==null)fenceRepositoryStoreV1(checkout);')

p=B+'🚧️fence/🟦️.ts'
one(p,'import {repositoryPartitionRowDirectoryV1} from "../📂️paths/🏠️short-root.ts";\n','''import {repositoryPartitionRowDirectoryV1} from "../📂️paths/🏠️short-root.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import placement from "../📂️paths/🧬️placement.json" with {type:"json"};

/** 🧺️ Sets the state variables of this process aside, so the state of a temporary checkout stays inside it; the returned call puts them back. */
export function setAsideMachineStateV1(environment:Record<string,string|undefined>=process.env):()=>void{
 const saved=[MACHINE_STATE_PROTOCOL_V1.environment,MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment,placement.environment].map(name=>[name,environment[name]] as const);
 for(const [name] of saved)delete environment[name];
 return ()=>{for(const [name,value] of saved)if(value!==undefined)environment[name]=value;};
}
''')

ASIDE='const restore=setAsideMachineStateV1();\nafterAll(restore);\n'
p=B+'🧪️tests/host-independent-fit.test.ts'
one(p,'import {expect,test} from "bun:test";','import {afterAll,expect,test} from "bun:test";')
one(p,'import cases from "./host-independent-fit.json" with {type:"json"};\n','import cases from "./host-independent-fit.json" with {type:"json"};\nimport {setAsideMachineStateV1} from "../🚧️fence/🟦️.ts";\n')
one(p,'requireOwnTestStateV1(process.env',ASIDE+'requireOwnTestStateV1(process.env')

p=L+'🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts'
one(p,'import{expect,test}from"bun:test";','import{afterAll,expect,test}from"bun:test";')
one(p,'import{requireOwnTestStateV1}','import{setAsideMachineStateV1}from"../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/🟦️.ts";\nimport{requireOwnTestStateV1}')
one(p,'requireOwnTestStateV1(tmpdir(),',ASIDE+'requireOwnTestStateV1(tmpdir(),')

p=L+'🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts'
one(p,'import {test,expect} from "bun:test";','import {afterAll,test,expect} from "bun:test";')
one(p,'import {requireOwnTestStateV1}','import {setAsideMachineStateV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/🟦️.ts";\nimport {requireOwnTestStateV1}')
one(p,'requireOwnTestStateV1(process.env','const node=registeredToolExecutableV1("node"),cargo=registeredToolExecutableV1("cargo");\n'+ASIDE+'requireOwnTestStateV1(process.env')
one(p,',saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;\n',';\n')
one(p,'}finally{if(saved===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync','}finally{rmSync')
one(p,'program:registeredToolExecutableV1("node"),','program:node,',2)
one(p,'program:registeredToolExecutableV1("cargo"),','program:cargo,')

REINSTALL='🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json'
p=B+'🚧️fence/📜️script.ts'
one(p,'import {guardLiveStateV1} from "./🟨️.mjs";\n','import {guardLiveStateV1} from "./🟨️.mjs";\nimport reinstall from "../../../../../'+REINSTALL+'" with {type:"json"};\n')
one(p,'const checkout=repositoryCheckoutRootV1(import.meta.dir);\n','const checkout=repositoryCheckoutRootV1(import.meta.dir);\nprocess.env[reinstall.optOut]??=reinstall.optOutValue;\n')

p=L+'🏗️build/🔬️test-file/🏃️run/🟦️.ts'
one(p,'import policy from "../🔣️.json" with {type:"json"};\n','import policy from "../🔣️.json" with {type:"json"};\nimport reinstall from "../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};\n')
one(p,'async function withCleanEnvironmentV1<T>','export async function withCleanEnvironmentV1<T>')
one(p,'try{return await work({...process.env,...rules.environment,','try{return await work({[reinstall.optOut]:reinstall.optOutValue,...process.env,...rules.environment,')

for path,t in edits.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(t)
for a,_,files in os.walk(S+'tree'):
    for f in files:
        path=os.path.relpath(os.path.join(a,f),S+'tree')
        if path not in bases: assert not os.path.exists(R+path),path;bases[path]=None
json.dump({"version":1,"id":"test-state-guard-stage","lane":"agent","title":"Test processes are refused every write below the live repository state","after":["foreign-root-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
