"""🛰️ Lays `a-restart-is-supervised-through-the-door-role-stage` from live's text (exact replacements, each once): since the sealed door starts its kernel as a child of its own, the kernel's parent is the door role and not the trampoline named in the supervisor token, so every restart kept the old kernel in memory and started a whole new door below it. The name of the variable stands in the module, because the native program has the schema of the restarts compiled in. usage, from the checkout root: python3 -I lay-supervised-restart-stage.py"""
import hashlib,json,os,shutil,sys
NAME="a-restart-is-supervised-through-the-door-role-stage";S=os.path.expanduser("~/.local/share/semio/"+NAME)
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";R=B+"🧷️format-stamps/🔄️reexec/";V=R+"🤝️supervision/"
edits={
V+"🟨️.mjs":[
('const policy=policySchema.$defs.Policy.const,restartExitCode=stampSchema.$defs.Protocol.const.exitCode;\n','const policy=policySchema.$defs.Policy.const,restartExitCode=stampSchema.$defs.Protocol.const.exitCode;\n/** 🪢️ The variable that names the process between a supervisor and its worker, as `supervisor>relay` (process ids). It stands here and not in the schema, because the native program has the schema compiled in. */\nexport const RESTART_RELAY_ENVIRONMENT_V1="SEMIO_STALE_REEXEC_RELAY";\n'),
('so a command a worker started on its own cannot answer to a supervisor that is not its parent. */','so a command a worker started on its own cannot answer to a supervisor that is not its parent. A door role between the two (`relaySupervisionV1`) names itself as the relay, and then the worker is the one whose actual parent is that relay. `pid` is the process that keeps the loop, whoever stands between. */'),
(' return Number.parseInt(pid,10)===parentPid&&/^[0-9a-f]{32}$/u.test(nonce??"")?{channel,nonce}:undefined;\n}\n',''' const supervisor=Number.parseInt(pid,10);
 return(supervisor===parentPid||environment[RESTART_RELAY_ENVIRONMENT_V1]===supervisor+">"+parentPid)&&/^[0-9a-f]{32}$/u.test(nonce??"")?{channel,nonce,pid:supervisor}:undefined;
}
/** 🪢️ The environment a process that only stands between a supervisor and its worker gives the worker: when this process is supervised itself it names itself as the relay, so the worker asks the supervisor for its replacement and ends, instead of staying loaded as the supervisor of a second door below it; without a supervisor of its own it passes the environment on unchanged. */
export function relaySupervisionV1(environment,parentPid=process.ppid,pid=process.pid){
 const supervision=supervisionOfV1(environment,parentPid);
 return supervision===undefined?environment:{...environment,[RESTART_RELAY_ENVIRONMENT_V1]:supervision.pid+">"+pid};
}
''')],
V+"🟨️.d.mts":[('parentPid?:number):Readonly<{channel:string;nonce:string}>|undefined;\n','parentPid?:number):Readonly<{channel:string;nonce:string;pid:number}>|undefined;\n/** 🪢️ The variable that names the process between a supervisor and its worker. */\nexport const RESTART_RELAY_ENVIRONMENT_V1:string;\n/** 🪢️ The environment a process between a supervisor and its worker gives the worker, so the worker still answers to that supervisor. */\nexport function relaySupervisionV1(environment:ReplacementEnvironmentV1,parentPid?:number,pid?:number):ReplacementEnvironmentV1;\n')],
R+"🟨️.mjs":[('await retainRestartResumptionsV1(parentPid)','await retainRestartResumptionsV1(supervised.pid)')],
B+"🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts":[
('import{runSealedDoorV1}from"../../🚦️trampoline/🚀️launch/🟦️.ts";\n','import{runSealedDoorV1}from"../../🚦️trampoline/🚀️launch/🟦️.ts";\nimport{relaySupervisionV1}from"../../../🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs";\n'),
('const pinned=pinnedCommandEnvironmentV1(environment,resolution,store),','const pinned=relaySupervisionV1(pinnedCommandEnvironmentV1(environment,resolution,store)),'),
('as for a command that starts its own kernel.\n','as for a command that starts its own kernel. It stands between the trampoline and the kernel and holds no restart loop, so it passes the supervision of the trampoline on.\n')],
R+"🧪️tests/🛡️resilience/🟦️.ts":[(',process.pid)).toEqual({channel,nonce});',',process.pid)).toEqual({channel,nonce,pid:process.pid});')],
V+"🧪️tests/🟦️.ts":[
('import {requestReplacementV1,supervisionOfV1,superviseWorkersV1} from "../🟨️.mjs";\n','import {relaySupervisionV1,requestReplacementV1,supervisionOfV1,superviseWorkersV1} from "../🟨️.mjs";\nimport relays from "./relay.json" with {type:"json"};\n'),
('const chain=(mode:"supervised"|"plain")=>{','const chain=(mode:"supervised"|"plain"|"relayed"|"door-role-silent")=>{'),
('const start=(argv,environment)=>new Promise(accept=>spawn(process.execPath,[${JSON.stringify(worker)},...argv],{stdio:"inherit",env:environment}).once("close",code=>accept(code)));','const start=(argv,environment)=>new Promise(accept=>spawn(process.execPath,[${JSON.stringify(between?role:worker)},...argv],{stdio:"inherit",env:environment}).once("close",code=>accept(code)));'),
('${mode==="supervised"?"await superviseWorkersV1','${mode!=="plain"?"await superviseWorkersV1'),
(' writeFileSync(trampoline,`',''' const between=mode==="relayed"||mode==="door-role-silent",role=join(base,"role.mjs");
 writeFileSync(role,`import{spawn}from"node:child_process";
import{relaySupervisionV1}from${JSON.stringify(supervision)};
spawn(process.execPath,[${JSON.stringify(worker)},...process.argv.slice(2)],{stdio:"inherit",env:${mode==="relayed"?"relaySupervisionV1(process.env)":"process.env"}}).once("close",code=>{process.exitCode=code;});
`);
 writeFileSync(trampoline,`''')]}
appended={V+"🧪️tests/🟦️.ts":'''
test("a worker answers to its supervisor only as its child or as the child of the relay the supervisor's own child declared",()=>{
 for(const row of relays){
  const environment={[policy.supervisorEnvironment]:row.supervisor+"."+"a".repeat(32),[policy.channelEnvironment]:"channel"},passed=relaySupervisionV1(environment,row.relay.parent,row.relay.pid);
  expect({name:row.name,supervisor:supervisionOfV1(passed,row.workerParent)?.pid??null}).toEqual({name:row.name,supervisor:row.answersTo});
 }
 expect(relaySupervisionV1({SEMIO_KEEP:"kept"},1,2)).toEqual({SEMIO_KEEP:"kept"});
});

test("with the door role between the trampoline and the kernel the chain stays one trampoline, and no kernel that asked for a restart stays loaded",()=>{
 const{run,workers,trampolines}=chain("relayed");
 expect(run.exitCode,run.stderr.toString()).toBe(7);
 expect(workers.map(row=>row.attempt)).toEqual([0,1,2,3]);
 expect(trampolines.length).toBe(1);
});

test("a door role that does not pass the supervision on leaves every kernel loaded above the next door (the observed incident)",()=>{
 const{run,trampolines}=chain("door-role-silent");
 expect(run.exitCode,run.stderr.toString()).toBe(7);
 expect(trampolines.length).toBe(4);
});
'''}
new={V+"🧪️tests/relay.json":json.dumps([
{"name":"child of the supervisor","supervisor":100,"relay":{"pid":900,"parent":800},"workerParent":100,"answersTo":100},
{"name":"child of the door role the supervisor started","supervisor":100,"relay":{"pid":200,"parent":100},"workerParent":200,"answersTo":100},
{"name":"command the kernel started on its own","supervisor":100,"relay":{"pid":200,"parent":100},"workerParent":300,"answersTo":None},
{"name":"process that inherited the token further down cannot make itself the relay","supervisor":100,"relay":{"pid":400,"parent":300},"workerParent":400,"answersTo":None}],indent=1)+"\n"}
if os.path.exists(S):shutil.rmtree(S)
bases={}
def put(path,text,base):
    bases[path]=None if base is None else hashlib.sha256(base).hexdigest()
    os.makedirs(os.path.dirname(S+"/tree/"+path),exist_ok=True);open(S+"/tree/"+path,"w",encoding="utf8").write(text)
    if base is not None:os.makedirs(S+"/base",exist_ok=True);open(S+"/base/"+bases[path],"wb").write(base)
for path,rows in edits.items():
    raw=open(path,"rb").read();text=raw.decode("utf8")
    for old,fresh in rows:
        if text.count(old)!=1:sys.exit(f"{path[-60:]}: {text.count(old)} times: {old[:90]}")
        text=text.replace(old,fresh)
    put(path,text+appended.get(path,""),raw)
for path,text in new.items():
    if os.path.exists(path):sys.exit("exists: "+path)
    put(path,text,None)
json.dump({"version":1,"id":NAME,"lane":"agent","title":"a restarted command does not keep its old kernel loaded: the door role passes the supervision of the trampoline on","bases":bases,"deletes":[]},open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print(len(bases),"files")
