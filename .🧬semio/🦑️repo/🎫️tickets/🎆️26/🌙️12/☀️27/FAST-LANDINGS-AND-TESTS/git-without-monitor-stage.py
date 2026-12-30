"""🔕️ Builds `git-asks-no-monitor-stage`: git started by our tools never asks the file monitor of the checkout, which can accept a question and never answer it. Usage: python3 -I git-without-monitor-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');N='git-asks-no-monitor-stage';S=H+N+'/';bases={}
P='🧰️framework/🔨️modules/🏃️process/';T=P+'🧰️tools/';L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';M=T+'🌿️git/🔕️monitor/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):bases[p]=None;put(p,t)
def edit(p,*pairs):
    b=open(R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
def quiet(p,*pairs):
    up=os.path.relpath(R+M+'🟦️.ts',os.path.dirname(R+p));line='import {gitQuietEnvironmentV1} from "'+up+'";\n'
    b=open(R+p,encoding='utf8').read();first=next(l for l in b.split('\n') if l.startswith('import '))
    edit(p,(first+'\n',line+first+'\n'),*pairs)
new(M+'🟦️.ts','''/** 🔕️ The environment under which git never asks the file monitor (`core.fsmonitor`) and writes no index on the side. A monitor may take a question and never answer; every question that reads the index (`ls-files`, `status`, `diff`, `grep`, `check-ignore`) then waits without end. The answer is the same without it, git looks at the files itself. A caller that sets `core.fsmonitor` in the same way keeps its own value, and other settings handed over this way stay.
 * @see https://git-scm.com/docs/git-config#Documentation/git-config.txt-GITCONFIGCOUNT
 * @see https://git-scm.com/docs/git-fsmonitor--daemon */
export function gitQuietEnvironmentV1<T extends string|undefined>(environment:Readonly<Record<string,T>>):Record<string,T|string>{
 const written=environment.GIT_CONFIG_COUNT||"0",count=/^\\d{1,4}$/u.test(written)?Number(written):undefined,result:Record<string,T|string>={GIT_OPTIONAL_LOCKS:"0",...environment};
 if(count===undefined)return result;
 for(let index=0;index<count;index++)if(environment["GIT_CONFIG_KEY_"+index]?.toLowerCase()==="core.fsmonitor")return result;
 return {...result,GIT_CONFIG_COUNT:String(count+1),["GIT_CONFIG_KEY_"+count]:"core.fsmonitor",["GIT_CONFIG_VALUE_"+count]:"false"};
}
''')
new(M+'🧪️tests/🔣️.json',json.dumps([
 {"name":"nothing handed over","given":{"PATH":"/bin"},"expected":{"PATH":"/bin","GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"}},
 {"name":"an empty count is none","given":{"GIT_CONFIG_COUNT":""},"expected":{"GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"}},
 {"name":"another setting stays","given":{"GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"user.name","GIT_CONFIG_VALUE_0":"a"},"expected":{"GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"2","GIT_CONFIG_KEY_0":"user.name","GIT_CONFIG_VALUE_0":"a","GIT_CONFIG_KEY_1":"core.fsmonitor","GIT_CONFIG_VALUE_1":"false"}},
 {"name":"the caller's own choice stays, whatever its case","given":{"GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsMonitor","GIT_CONFIG_VALUE_0":"true"},"expected":{"GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsMonitor","GIT_CONFIG_VALUE_0":"true"}},
 {"name":"locks the caller wants stay","given":{"GIT_OPTIONAL_LOCKS":"1"},"expected":{"GIT_OPTIONAL_LOCKS":"1","GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"core.fsmonitor","GIT_CONFIG_VALUE_0":"false"}},
 {"name":"a count that is no number is left for git to refuse","given":{"GIT_CONFIG_COUNT":"x"},"expected":{"GIT_OPTIONAL_LOCKS":"0","GIT_CONFIG_COUNT":"x"}}],ensure_ascii=False,indent=1)+'\n')
new(M+'🧪️tests/🐍️.py','''"""🔕️ Independent oracle of `🔣️.json`: the environment git gets, written from git's own rule for `GIT_CONFIG_COUNT`."""
import json,os
rows=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
def quiet(given):
    out=dict(given);out.setdefault("GIT_OPTIONAL_LOCKS","0");text=given.get("GIT_CONFIG_COUNT") or "0"
    if not (text.isascii() and text.isdigit() and len(text)<5):return out
    n=int(text);keys=[given.get("GIT_CONFIG_KEY_%d"%i,"").lower() for i in range(n)]
    if "core.fsmonitor" not in keys:out.update({"GIT_CONFIG_COUNT":str(n+1),"GIT_CONFIG_KEY_%d"%n:"core.fsmonitor","GIT_CONFIG_VALUE_%d"%n:"false"})
    return out
print(json.dumps([quiet(row["given"]) for row in rows]))
''')
new(M+'🧪️tests/🟦️.ts','''/** 🔕️ Law: the environment of git switches the monitor off and keeps everything else, as the vectors and the Python oracle say, and git itself then sees it off. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {gitQuietEnvironmentV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("the environment equals the vectors and the oracle",()=>{
 const oracle=JSON.parse(spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}).stdout) as unknown[];
 for(const [index,row] of cases.entries()){const got=gitQuietEnvironmentV1(row.given as Record<string,string>);expect(got,row.name).toEqual(row.expected as never);expect(oracle[index],row.name).toEqual(got);}
});
test("git reads the monitor as off",()=>{expect(spawnSync("git",["config","--get","core.fsmonitor"],{encoding:"utf8",env:gitQuietEnvironmentV1(process.env) as NodeJS.ProcessEnv}).stdout.trim()).toBe("false");});
''')
edit(T+'🌿️environment/🟦️.ts',('import { TOOL_REGISTRY_V1, type ToolEntryV1','import { gitQuietEnvironmentV1 } from "../🌿️git/🔕️monitor/🟦️.ts";\nimport { TOOL_REGISTRY_V1, type ToolEntryV1'),
 ('then what the caller passed explicitly. */','then what the caller passed explicitly; git never asks the file monitor of a checkout.\n * @see ../🌿️git/🔕️monitor/🟦️.ts */'),
 ('  return Object.fromEntries(result);\n}','  return entry.id === "git" ? gitQuietEnvironmentV1(Object.fromEntries(result)) : Object.fromEntries(result);\n}'))
B=L+'🏗️build/'
quiet(B+'🧹️cache-gc/🏃️runner/🟦️.ts',('"--directory"],{cwd:workspace,stdio:["ignore","pipe","ignore"],windowsHide:true}','"--directory"],{cwd:workspace,env:gitQuietEnvironmentV1(process.env),stdio:["ignore","pipe","ignore"],windowsHide:true}'))
quiet(B+'🚉️land/🎭️stage-run/🐑️clone/🟦️.ts',('"ls-files","-z",...args],{stdio:["ignore","pipe","ignore"]','"ls-files","-z",...args],{env:gitQuietEnvironmentV1(process.env),stdio:["ignore","pipe","ignore"]'))
quiet(B+'🔬️test-file/🟦️.ts',('"*.rs"],{encoding:"utf8",timeout:30000}','"*.rs"],{encoding:"utf8",env:gitQuietEnvironmentV1(process.env),timeout:30000}'))
quiet(B+'🔬️test-file/🧰️needs/🟦️.ts',('{cwd,env:environment,encoding:"utf8",timeout:30000','{cwd,env:gitQuietEnvironmentV1(environment),encoding:"utf8",timeout:30000'))
quiet(L+'🕸️dependencies/🚧️testkit-leaks/🟦️.ts',('"*Cargo.toml"], { cwd: root, stdout: "pipe" }','"*Cargo.toml"], { cwd: root, env: gitQuietEnvironmentV1(process.env), stdout: "pipe", timeout: 120_000 }'))
quiet(P+'📦️artifacts/🏗️native-build/📏️path-envelope/📐️budget/🟦️.ts',('{windowsHide:true,cwd:workspace,maxBuffer:1<<30}','{windowsHide:true,cwd:workspace,env:gitQuietEnvironmentV1(process.env),timeout:120_000,maxBuffer:1<<30}'))
quiet(L+'🧼️workspace-cleanup/🔍️candidate-discovery/🟦️.ts',('{cwd:root, env, timeout, killSignal:"SIGKILL"}','{cwd:root, env:gitQuietEnvironmentV1(env), timeout, killSignal:"SIGKILL"}'))
quiet(L+'🧼️workspace-cleanup/🛡️ticket-output-guard/🟦️.ts',('{cwd:root,env:environment,encoding:"utf8",timeout:TICKET_OUTPUT_GUARD_POLICY_V1','{cwd:root,env:gitQuietEnvironmentV1(environment),encoding:"utf8",timeout:TICKET_OUTPUT_GUARD_POLICY_V1'))
quiet(L+'🏃️process/🌿️environment/🌳️git/🟦️.ts',('  delete env.GIT_WORK_TREE;\n  return env;','  delete env.GIT_WORK_TREE;\n  return gitQuietEnvironmentV1(env);')) if False else None
new(T+'🌿️git/🧪️tests/🔕️silent-monitor/🟦️.ts','''/** 🔕️ Law by behaviour alone, so the same bytes are red on a text without the rule: with a file monitor that takes every question and never answers, the tools still get their answer from git and never ask it.
 * @see ../../🔕️monitor/🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {devNull,tmpdir} from "node:os";
import {join} from "node:path";
import {routeRegisteredCommandV1} from "../../../🔌️funnel/🟦️.ts";
import {runToolSyncV1,runToolV1,startToolV1} from "../../../🏃️run/🟦️.ts";
import {gitOutputSyncV1} from "../../🟦️.ts";
import {testFileIncludingCratesV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🟦️.ts";
import {stageCloneIndexV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🐑️clone/🟦️.ts";
import {trackedFilesV1} from "../../../../📦️artifacts/🏗️native-build/📏️path-envelope/📐️budget/🟦️.ts";

for(const name of Object.keys(process.env))if(/^GIT_(?:CONFIG_|OPTIONAL_LOCKS|DIR$|WORK_TREE$)/u.test(name))delete process.env[name];
const LIMIT=4000,scratch=realpathSync(mkdtempSync(join(tmpdir(),"silent-monitor-"))),root=join(scratch,"w"),asked=join(scratch,"asked"),outer={...process.env,GIT_CONFIG_GLOBAL:devNull,GIT_CONFIG_NOSYSTEM:"1"};
beforeAll(()=>{
 mkdirSync(join(root,"c/src"),{recursive:true});writeFileSync(join(root,"c/Cargo.toml"),'[package]\\\\nname="c"\\\\n');writeFileSync(join(root,"c/src/lib.rs"),'const X:&str=include_str!("../data/x.json");\\\\n');
 const hook=join(scratch,"hook.sh");writeFileSync(hook,'#!/bin/sh\\\\necho asked >> "'+asked+'"\\\\nexec sleep 15\\\\n');chmodSync(hook,0o755);
 for(const args of [["init","-q","."],["add","."],["-c","user.name=t","-c","user.email=t@t.invalid","commit","-qm","t"],["config","core.fsmonitor",hook]]){const run=spawnSync("git",args,{cwd:root,env:outer,encoding:"utf8"});expect(run.status,run.stderr).toBe(0);}
});
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const FILES=["c/Cargo.toml","c/src/lib.rs"],list=["ls-files","-z"],split=(text:string|undefined)=>(text??"").split("\\\\0").filter(Boolean);
/** 🧭️ Every way our code starts git on a checkout, each with a limit so that a hang is a red and not a hang. */
const ways:Readonly<Record<string,()=>Promise<unknown>|unknown>>={
 "the synchronous tool run":()=>split(runToolSyncV1("git",list,{cwd:root,encoding:"utf8",timeout:LIMIT}).stdout),
 "the one-line question":()=>split(gitOutputSyncV1(list,{cwd:root,timeout:LIMIT})),
 "the asynchronous tool run":async()=>split((await runToolV1("git",list,{cwd:root,capture:true,check:false,timeout:LIMIT})).stdout),
 "the started process":()=>new Promise(done=>{const child=startToolV1("git",list,{cwd:root,timeout:LIMIT,stdio:["ignore","pipe","ignore"]}),chunks:Buffer[]=[];child.stdout.on("data",(chunk:Buffer)=>chunks.push(chunk));child.on("close",()=>done(split(Buffer.concat(chunks).toString("utf8"))));}),
 "the funnel of owned commands":()=>{const routed=routeRegisteredCommandV1("git",list,root);return split(spawnSync(routed.command,[...routed.arguments],{cwd:root,env:routed.environment as NodeJS.ProcessEnv,encoding:"utf8",timeout:LIMIT}).stdout);},
};
for(const [name,ask] of Object.entries(ways))test(name+" gets its answer and asks no monitor",async()=>{rmSync(asked,{force:true});expect(await ask()).toEqual(FILES);expect(existsSync(asked)).toBe(false);},20_000);

test("the files a new test copy is cloned from are listed without the monitor",async()=>{rmSync(asked,{force:true});const index=await stageCloneIndexV1(root,["c"],["node_modules"],[],AbortSignal.timeout(LIMIT));expect(index?.tracked).toEqual(FILES);expect(existsSync(asked)).toBe(false);},20_000);
test("the search for crates that take a file in asks no monitor",()=>{rmSync(asked,{force:true});const live=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;try{testFileIncludingCratesV1(root,"c/data/x.json");}finally{if(live!==undefined)process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=live;}expect(existsSync(asked)).toBe(false);},45_000);
test("the tracked files of a path budget are listed without the monitor",()=>{rmSync(asked,{force:true});expect([...trackedFilesV1(root)].sort()).toEqual(FILES);expect(existsSync(asked)).toBe(false);},60_000);
'''.replace('\\\\\\\\','\\\\').replace('\\\\','\\'))
json.dump({"version":1,"id":N,"lane":"agent","title":"Git started by our tools never waits for the file monitor","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
