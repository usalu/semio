"""🧯️ Builds machine-command-guard-stage after test-state-guard-stage and fleet-absent-stage: test processes start no listed program with a changing command. The new files lie in `machine-command-guard/`."""
import hashlib,json,os
H=os.path.dirname(os.path.abspath(__file__))+'/machine-command-guard/';S=os.path.expanduser('~/.local/share/semio/machine-command-guard-stage/')
AHEAD=os.path.expanduser('~/.local/share/semio/test-state-guard-stage/tree/')
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/';F=B+'🚧️fence/';M=F+'🧯️machine-commands/';U=B+'🧪️tests/🧯️machine-commands/'
bases={};files={}
p=F+'🟨️.mjs';data=open(AHEAD+p,'rb').read();h=hashlib.sha256(data).hexdigest();bases[p]=h;os.makedirs(S+'base',exist_ok=True);open(S+'base/'+h,'wb').write(data);t=data.decode()
for a,b in [
 ('import journal from','import {machineCommandRefusalV1,startedCommandsV1} from "./🧯️machine-commands/🟨️.mjs";\nimport journal from'),
 ('/** 🚼️ Refuses, in a test process, to start a program that is handed the live store. */\nfunction guardStartsV1(stores,holder,keys){','/** 🚼️ Refuses, in a test process, to start a program with a command that changes this machine, or one that is handed the live store. */\nfunction guardStartsV1(stores,holder,keys,checkouts){'),
 ('  const error=handedV1(stores,key,options?.env??process.env,words);\n','  const environment=options?.env??process.env;\n  const error=machineCommandRefusalV1(startedCommandsV1(key,args),{environment,cwd:options?.cwd?String(options.cwd):process.cwd(),checkouts})??handedV1(stores,key,environment,words);\n'),
 ('export function installLiveStateGuardV1(directories,stores=[]){','export function installLiveStateGuardV1(directories,stores=[],checkouts=[]){'),
 (' guardStartsV1(stores,childProcess,["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"]);',' guardStartsV1(stores,childProcess,["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"],checkouts);'),
 ('  guardStartsV1(stores,Bun,["spawn","spawnSync"]);','  guardStartsV1(stores,Bun,["spawn","spawnSync"],checkouts);'),
 ('installLiveStateGuardV1(guard.directories,guard.stores);','installLiveStateGuardV1(guard.directories,guard.stores,guard.checkouts);'),
]:
    assert t.count(a)==1,(a[:90],t.count(a));t=t.replace(a,b)
files[p]=t
p=F+'🟨️.d.mts';data=open(AHEAD+p,'rb').read();h=hashlib.sha256(data).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(data);t=data.decode()
a='stores?:readonly string[]):void;';assert t.count(a)==1;files[p]=t.replace(a,'stores?:readonly string[],checkouts?:readonly string[]):void;')
for folder,target,names in [('mod',M,['🔣️.json','🟨️.mjs','🟨️.d.mts','🧬️schema/🔣️.json']),('tests',U,['🔣️.json','🐍️.py','🔬️probe.mjs','🟦️.test.ts'])]:
    for name in names:
        bases[target+name]=None;files[target+name]=open(H+folder+'/'+name,encoding='utf8').read()
for path,text in files.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
json.dump({"version":1,"id":"machine-command-guard-stage","lane":"agent","title":"Test processes start no listed program with a command that changes this machine","after":["test-state-guard-stage","fleet-absent-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(files),'files')
