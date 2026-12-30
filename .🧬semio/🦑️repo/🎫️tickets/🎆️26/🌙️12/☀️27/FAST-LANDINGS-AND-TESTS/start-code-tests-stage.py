"""🧼️ Builds `start-code-tests-say-what-holds-stage` (tests only, directly on live): the start code's tests take away the pin they inherit from their runner, the refresh vectors say that `fleet status` is stored-only, and the dependency-sync law keeps its checkout snapshot in a folder of its own. Usage: python3 -I start-code-tests-stage.py"""
import os as _os;_os.environ['SEMIO_REPO_SELF_REINSTALL']='off'  # a direct call of repo may start its own reinstall on the hub (29 December)
import glob,hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='start-code-tests-say-what-holds-stage';S=H+ID+'/'
D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/'
FIXTURE=D+'🧪️tests/🧫️fixtures/🧼️unpinned.ts'
FALLBACK=D+'🧪️tests/🛟️fallback/🟦️.ts';RESCUE=D+'🚦️trampoline/🛟️fallback/🧪️tests/🟦️.ts';SCOPE=D+'🪪️pin-scope/🧪️tests/🟦️.ts'
VECTORS=D+'🚦️trampoline/🧪️tests/host-start-refresh.json';REFRESH=D+'🚦️trampoline/🧪️tests/host-start-refresh.test.ts'
ORIGIN=D+'🚦️trampoline/🧪️tests/📦️dependency-origin/🟦️.test.ts'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
def put(path,text):
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
def write(path,*swaps):
    raw=open(R+path,'rb').read();digest=hashlib.sha256(raw).hexdigest();bases[path]=digest;open(S+'base/'+digest,'wb').write(raw);text=raw.decode()
    for old,new,count in swaps:
        assert text.count(old)==count,(path,text.count(old),old);text=text.replace(old,new)
    put(path,text)
assert not os.path.exists(R+FIXTURE);bases[FIXTURE]=None
put(FIXTURE,'''/** 🧼️ The environment a test hands to what it starts: its own, without what a pinned start of the runner left in it. The names come from the pin-scope policy, so a variable added there is taken away too.
 * @see ../../🪪️pin-scope/🧬️schema/🔣️.json */
import{pinScopePolicyV1}from"../../🪪️pin-scope/🟦️.ts";

export const unpinnedEnvironmentV1=(environment:Readonly<Record<string,string|undefined>>=process.env):Record<string,string|undefined>=>Object.fromEntries(Object.entries(environment).filter(([name])=>!pinScopePolicyV1.scoped.includes(name)));
''')
write(FALLBACK,
 ('import{readSealedPointerV1,sealedEntryOfV1}from"../../🟦️.ts";\n','import{readSealedPointerV1,sealedEntryOfV1}from"../../🟦️.ts";\nimport{unpinnedEnvironmentV1}from"../🧫️fixtures/🧼️unpinned.ts";\n',1),
 ('env:{...process.env,FIXTURE_ROOT:root,','env:{...unpinnedEnvironmentV1(),FIXTURE_ROOT:root,',1))
write(RESCUE,
 ('import{readdirSync}from"node:fs";\n','import{readdirSync}from"node:fs";\nimport{unpinnedEnvironmentV1}from"../../../🧪️tests/🧫️fixtures/🧼️unpinned.ts";\n',1),
 ('environment:{...process.env,TEST_MARKER:marker}','environment:{...unpinnedEnvironmentV1(),TEST_MARKER:marker}',1),
 ('environment:{...process.env,TEST_READY:ready,TEST_MARKER:marker}','environment:{...unpinnedEnvironmentV1(),TEST_READY:ready,TEST_MARKER:marker}',1))
write(SCOPE,
 ('const probeScript=','const probeScript=',1),
 ('env:{...process.env,...environment}}).stdout.trim();','env:{...unpinnedEnvironmentV1(),...environment}}).stdout.trim();',1))
scope=open(S+'tree/'+SCOPE,encoding='utf8').read();last=[line for line in scope.split('\n') if line.startswith('import')][-1];assert scope.count(last+'\n')==1
put(SCOPE,scope.replace(last+'\n',last+'\nimport{unpinnedEnvironmentV1}from"../../🧪️tests/🧫️fixtures/🧼️unpinned.ts";\n'))
write(VECTORS,('{"argv":["repo","fleet","status"],"skip":false}','{"argv":["repo","fleet","status"],"skip":true}',1))
write(REFRESH,("IN ('capacity','fleet','leases')","IN ('capacity','leases')",1))
write(ORIGIN,
 ('import cases from "./🔣️.json" with {type:"json"};\n','import cases from "./🔣️.json" with {type:"json"};\nimport snapshotSchema from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};\n',1),
 (''' const origin=await realpath(await mkdtemp(join(tmpdir(),"repo-sealed-dependency-origin-")));let id:string|undefined;
 try{''',''' const origin=await realpath(await mkdtemp(join(tmpdir(),"repo-sealed-dependency-origin-")));let id:string|undefined;
 const home=await realpath(await mkdtemp(join(tmpdir(),"repo-sealed-dependency-home-"))),variable=snapshotSchema.definitions.Protocol.const.shortBase.variable,chosen=process.env[variable];
 process.env[variable]=home;
 try{''',1),
 ('  await rm(origin,{recursive:true,force:true});\n','  await rm(origin,{recursive:true,force:true});\n  await rm(home,{recursive:true,force:true});\n  if(chosen===undefined)delete process.env[variable];else process.env[variable]=chosen;\n',1))
json.dump({"version":1,"id":ID,"lane":"agent","title":"Start-code tests take away the inherited pin, say that fleet status is stored-only and keep their snapshot in a folder of their own","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
for other in ('test-copies-never-publish-stage','publishing-holds-a-broken-file-stage'):
    found=json.load(open(H+other+'/stage.json',encoding='utf8'))['bases']
    print(other,'shared:',sorted(set(found)&set(bases)) or 'none')
print(len(bases),'files')
