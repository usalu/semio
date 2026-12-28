"""🧯️ Builds machine-guard-2-stage on test-guards-a-stage: the guard against commands that change this machine, with shell stand-ins and the runner's own folders. The new files lie in `machine-guard-2/`; `guards-repair-2.py` is applied last."""
import hashlib,json,os,shutil,subprocess,sys
R='/Users/ueli/Documents/semio/';H=os.path.dirname(os.path.abspath(__file__))+'/';S=os.path.expanduser('~/.local/share/semio/machine-guard-2-stage/');A=os.path.expanduser('~/.local/share/semio/test-guards-a-stage/tree/')
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/';F=B+'🚧️fence/';M=F+'🧯️machine-commands/';U=B+'🧪️tests/🧯️machine-commands/'
TOPOLOGY='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🧪️tests/🟦️.ts'
bases={};files={}
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def edit(path,*pairs):
    source=A+path if os.path.exists(A+path) else R+path;data=open(source,'rb').read();h=hashlib.sha256(data).hexdigest();bases[path]=h;open(S+'base/'+h,'wb').write(data);t=data.decode()
    for a,b,*count in pairs:
        assert t.count(a)==(count[0] if count else 1),(path[-60:],a[:90],t.count(a));t=t.replace(a,b)
    files[path]=t

edit(F+'🟨️.mjs',
 ('import journal from','import {machineCommandRefusalV1,startedCommandsV1} from "./🧯️machine-commands/🟨️.mjs";\nimport journal from'),
 ('/** 🚼️ Refuses, in a test process, to start a program that is handed the live store. */\nfunction guardStartsV1(stores,holder,keys){','/** 🚼️ Refuses, in a test process, to start a program with a command that changes this machine, or one that is handed the live store. */\nfunction guardStartsV1(stores,holder,keys,checkouts,own){'),
 ('  const error=handedV1(stores,key,environment,words);\n','  const error=machineCommandRefusalV1(startedCommandsV1(key,args),{environment,cwd:options?.cwd?String(options.cwd):process.cwd(),checkouts,own})??handedV1(stores,key,environment,words);\n'),
 ('checkouts=[],account=accountHomeV1){','checkouts=[],account=accountHomeV1,own=[]){'),
 (' guardStartsV1(stores,childProcess,["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"]);',' guardStartsV1(stores,childProcess,["spawn","spawnSync","exec","execSync","execFile","execFileSync","fork"],checkouts,own);'),
 ('  guardStartsV1(stores,Bun,["spawn","spawnSync"]);','  guardStartsV1(stores,Bun,["spawn","spawnSync"],checkouts,own);'),
 ('home:(ports.account??accountHomeV1)()}','home:(ports.account??accountHomeV1)(),own:ports.own??[]}'),
 ('guard.checkouts,()=>guard.home);','guard.checkouts,()=>guard.home,guard.own);'))
edit(F+'🟨️.d.mts',('account?:()=>string):void;\nexport function guardLiveStateV1','account?:()=>string,own?:readonly string[]):void;\nexport function guardLiveStateV1'),('ports?:Readonly<{account?:()=>string}>):void;','ports?:Readonly<{account?:()=>string;own?:readonly string[]}>):void;'))
edit(F+'📜️script.ts',
 ('import {guardLiveStateV1} from "./🟨️.mjs";\n','import {guardLiveStateV1} from "./🟨️.mjs";\nimport {sandboxParentsV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/📐️layout/🟦️.ts";\n'),
 ('guardLiveStateV1(checkout===null?[]:[checkout]);','guardLiveStateV1(checkout===null?[]:[checkout],process.env,{own:sandboxParentsV1().roots});'))
# The cases of the provision shell that would reach the real program in a branch they do not take name their own stand-ins.
edit(TOPOLOGY,
 ('WORKTREE=/tmp/fleet-root\\n${runner}\\nrun_as /usr/bin/printenv','WORKTREE=/tmp/fleet-root\\nsudo(){ return 97; }\\n${runner}\\nrun_as /usr/bin/printenv'),
 ('NEEDS_NATIVE=${options.needed??1}; PLATFORM=linux\\nrun_as(){ "$@"; }\\n','NEEDS_NATIVE=${options.needed??1}; PLATFORM=linux\\nrun_as(){ "$@"; }\\nsudo(){ return 1; }\\nsystemctl(){ :; }\\n'),
 ('ensure_daemon_logs(){ :; }\\n${loaded}\\nload_agent','ensure_daemon_logs(){ :; }\\nsystemctl(){ :; }\\n${loaded}\\nload_agent'),
 ("fail(){ printf 'FAIL %s\\\\n' \"$*\"; exit 3; }; ${block}\\n${body}`","fail(){ printf 'FAIL %s\\\\n' \"$*\"; exit 3; }; systemctl(){ :; }; ${block}\\n${body}`"))
edit('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🥾️provision/🧪️tests/🟦️.ts',
 ('install_nfs_client(){ :; }\\nsha256_of()','install_nfs_client(){ :; }\\nmount(){ return 1; }\\nsha256_of()'),
 ('${cleanup}\\n${guard}\\nrun_as(){ "$@"; }\\n${body}','umount(){ :; }\\n${cleanup}\\n${guard}\\nrun_as(){ "$@"; }\\n${body}'))
edit('🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧪️tests/🛡️system-packages/🟦️.ts',
 ('expect(run(0, "", {SEMIO_SYSTEM_PACKAGES: "off"})).toBe(1);','expect(run(0, "sudo() { return 1; }", {SEMIO_SYSTEM_PACKAGES: "off"})).toBe(1);'))
for folder,target,names in [('mod',M,['🔣️.json','🟨️.mjs','🟨️.d.mts','🧬️schema/🔣️.json']),('tests',U,['🔣️.json','🐍️.py','🔬️probe.mjs','🟦️.test.ts'])]:
    for name in names:
        assert not os.path.exists(R+target+name);bases[target+name]=None;files[target+name]=open(H+'machine-guard-2/'+folder+'/'+name,encoding='utf8').read()
for path,text in files.items():
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
json.dump({"version":1,"id":"machine-guard-2-stage","lane":"agent","title":"Test processes start no listed program with a command that changes this machine","after":["test-guards-a-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(files),'files')
# guards-repair-2.py is contained in the sources of machine-guard-2/; machine-guard-2-made.py adds the rest.
subprocess.run([sys.executable,'-I',H+'machine-guard-2-made.py','--built'],check=True)
