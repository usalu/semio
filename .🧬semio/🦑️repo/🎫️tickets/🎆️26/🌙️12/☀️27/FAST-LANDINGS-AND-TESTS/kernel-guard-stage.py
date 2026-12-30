"""🔒️ Builds `kernel-guard-stage` on top of `machine-guard-2-stage`: on macOS every Bun test process confines itself so that the kernel refuses launchctl to it and all its children. usage: python3 -I kernel-guard-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');G=H+'machine-guard-2-stage/tree/';S=H+'kernel-guard-stage/'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/';F=B+'🚧️fence/';M=F+'🧯️machine-commands/';L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(G+p if os.path.exists(G+p) else R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p,t.count(a),a[:70]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)
own=['🌐️remote-execution/🔒️sandbox/🧪️tests/🟦️.ts','🌐️remote-execution/⌨️command/🧪️tests/🟦️.ts','🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts','🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts','🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🟦️.ts','🌐️remote-execution/🧪️tests/🟦️.ts','📥️inputs/🔭️read-oracle/🧪️tests/🟦️.ts']
own.append('🚧️fence/🧯️machine-commands/🔒️kernel/🧪️tests/🟦️.ts')
for p in own[:-1]:assert os.path.exists(R+L+p),p
edit(M+'🔣️.json',(' "refused": {\n',' "kernel": {\n  "programs": ["/bin/launchctl"],\n  "sandboxed": '+json.dumps(own,ensure_ascii=False)+',\n  "missing": {\n   "en": "The kernel guard of the tests is not active ({reason}); a script file that a test starts could reach the service manager. The guard on started commands still holds.",\n   "de": "Der Kernel-Schutz der Tests ist nicht aktiv ({reason}); eine Skriptdatei, die ein Test startet, könnte den Dienstverwalter erreichen. Der Schutz der gestarteten Befehle gilt weiter."\n  }\n },\n "refused": {\n'))
edit(M+'🧬️schema/🔣️.json',('"exceptions", "refused"]','"exceptions", "kernel", "refused"]'),('  "refused": {"$ref": "#/definitions/Text"}\n','  "kernel": {"$ref": "#/definitions/Kernel"},\n  "refused": {"$ref": "#/definitions/Text"}\n'),(' "definitions": {\n',' "definitions": {\n  "Kernel": {\n   "description": "What the macOS kernel refuses to start to every Bun test process and its children, whatever way it is called; `sandboxed` are the test files that apply a sandbox of their own, which a confined process cannot.",\n   "type": "object",\n   "additionalProperties": false,\n   "required": ["programs", "sandboxed", "missing"],\n   "properties": {"programs": {"$ref": "#/definitions/Words"}, "sandboxed": {"$ref": "#/definitions/Words"}, "missing": {"$ref": "#/definitions/Text"}}\n  },\n'))
new(M+'🔒️kernel/🟦️.ts','''/** 🔒️ The kernel's own refusal for test processes on macOS: a Bun test process confines itself before any test file is loaded, and every program it starts, a script file too, inherits it. The guard on started commands reads only what a test process starts itself; a script file once registered a test's service in the place of the machine's real one (28 December 2026).
 * @see ../🔣️.json `kernel` @see https://bun.com/docs/runtime/ffi */
import {spawnSync} from "node:child_process";
import policy from "../🔣️.json" with {type:"json"};

/** 🧾️ The whole command line of this process: a preload sees only the first test file in `process.argv`. */
export const commandLineV1=():string=>{const run=spawnSync("/bin/ps",["-ww","-o","args=","-p",String(process.pid)],{encoding:"utf8",timeout:5000,env:{LC_ALL:"en_US.UTF-8"}});return run.status===0?run.stdout.normalize("NFC"):process.argv.join(" ");};
const quoted=(path:string):string=>JSON.stringify(path);
/** 📜️ The profile: everything is allowed except starting `programs`; `ps` is set-uid, which a confined process could not start otherwise. */
export const kernelProfileV1=(programs:readonly string[]=policy.kernel.programs):string=>`(version 1)(allow default)(deny process-exec* ${programs.map(path=>`(literal ${quoted(path)})`).join(" ")})(allow process-exec* (with no-sandbox) (literal "/bin/ps"))`;

/** 🎯️ Whether a process with this command line is confined: not when any of its test files is one that applies its own sandbox or one that an exception lets reach the real service manager. */
export const kernelGuardsV1=(platform:string,line:string,environment:Readonly<Record<string,string|undefined>>):boolean=>platform==="darwin"&&!policy.kernel.sandboxed.some(test=>line.includes(test))&&!policy.exceptions.some(row=>row.environment!==undefined&&line.includes(row.test)&&Object.entries(row.environment).every(([name,value])=>environment[name]===value));

/** 🚫️ Whether every program of the policy is refused to this process already, tried with a call that only reads. */
export const kernelRefusesV1=(programs:readonly string[]=policy.kernel.programs):boolean=>programs.every(program=>["EPERM","EACCES"].includes((spawnSync(program,["version"],{stdio:"ignore",timeout:5000}).error as {code?:string}|undefined)?.code??""));

/** 🔐️ Confines this process for good; answers why it could not, `undefined` when it is confined. A process that inherited a confinement cannot take a profile with an unconfined program again: it is confined when the programs are refused to it already. */
export async function confineProcessV1(programs:readonly string[]=policy.kernel.programs,library="/usr/lib/libsandbox.1.dylib"):Promise<string|undefined>{
 try{
  const {CString,FFIType,dlopen,ptr}=await import("bun:ffi"),{symbols}=dlopen(library,{sandbox_init:{args:[FFIType.ptr,FFIType.u64,FFIType.ptr],returns:FFIType.i32},sandbox_check:{args:[FFIType.i32,FFIType.ptr,FFIType.i32],returns:FFIType.i32}});
  if(symbols.sandbox_check(process.pid,null,0)!==0&&kernelRefusesV1(programs))return undefined;
  const text=Buffer.from(kernelProfileV1(programs)+"\\0"),error=new BigUint64Array(1);
  return symbols.sandbox_init(ptr(text),0,ptr(error))===0?undefined:error[0]?new CString(Number(error[0]) as never).toString():"sandbox_init";
 }catch(error){return String((error as Error).message??error);}
}

/** 🚼️ What the test preload calls: confines the process when it is to be guarded and says in both languages when that fails. */
export async function guardServicesByKernelV1(ports:Readonly<{platform?:string;line?:()=>string;environment?:Readonly<Record<string,string|undefined>>;confine?:()=>Promise<string|undefined>;say?:(line:string)=>void}>={}):Promise<"confined"|"exempt"|"missing">{
 const platform=ports.platform??process.platform;
 if(platform!=="darwin"||!kernelGuardsV1(platform,(ports.line??commandLineV1)(),ports.environment??process.env))return "exempt";
 const reason=await (ports.confine??confineProcessV1)();
 if(reason===undefined)return "confined";
 for(const language of ["en","de"] as const)(ports.say??(line=>process.stderr.write(line+"\\n")))(policy.kernel.missing[language].replace("{reason}",reason));
 return "missing";
}
''')
edit(F+'📜️script.ts',('import {fenceRepositoryStoreV1} from "./🟦️.ts";\n','import {fenceRepositoryStoreV1} from "./🟦️.ts";\nimport {guardServicesByKernelV1} from "./🧯️machine-commands/🔒️kernel/🟦️.ts";\n'),('if(checkout!==null)fenceRepositoryStoreV1(checkout);','if(checkout!==null)fenceRepositoryStoreV1(checkout);\nawait guardServicesByKernelV1();'))
new(M+'🔒️kernel/🧪️tests/🔬️confined.ts','''/** 🔬️ Confines itself against an invented service manager and tries every way to start it, script files included. Usage: bun 🔬️confined.ts <launchctl> <script> */
import {confineProcessV1} from "../🟦️.ts";
const [tool,script]=process.argv.slice(2) as [string,string],reason=await confineProcessV1([tool,"/bin/launchctl"]);
const ran=(argv:string[]):number|string=>{try{return Bun.spawnSync(argv,{stdout:"ignore",stderr:"ignore"}).exitCode;}catch(error){return (error as {code?:string}).code??"refused";}};
const rows={path:ran([tool,"bootstrap","x"]),shell:ran(["/bin/sh","-c",`${tool} load x`]),script:ran([script]),clean:ran(["env","-i","/bin/sh",script]),detached:ran(["python3","-c","import subprocess,sys;sys.exit(subprocess.Popen([sys.argv[1]],start_new_session=True).wait())",script]),grandchild:ran([process.execPath,"-e",`process.exit(Bun.spawnSync([${JSON.stringify(script)}],{stderr:"ignore"}).exitCode)`]),real:ran(["/bin/launchctl","version"])};
console.log(JSON.stringify({reason:reason??null,rows,ps:ran(["ps","-p","1"]),plain:ran(["/usr/bin/true"])}));
''')
new(M+'🔒️kernel/🧪️tests/🟦️.ts','''/** 🧪️ Laws of the kernel guard: an invented `launchctl` is reached in no way, from a script file neither, ordinary programs start, the named tests are left alone, and a guard that fails says so. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {commandLineV1,confineProcessV1,guardServicesByKernelV1,kernelGuardsV1,kernelProfileV1} from "../🟦️.ts";

test.skipIf(process.platform!=="darwin")("no way of starting reaches the service manager from a confined process, and the same script reaches it from a free one",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"kernel-guard-"))),tool=join(root,"launchctl"),script=join(root,"script.sh"),log=join(root,"calls");
 try{
  writeFileSync(tool,`#!/bin/sh\\necho called >> '${log}'\\n`);writeFileSync(script,`#!/bin/sh\\n'${tool}' bootstrap gui/501 x.plist\\n`);for(const file of [tool,script])chmodSync(file,0o755);
  const run=spawnSync(process.execPath,[join(import.meta.dir,"🔬️confined.ts"),tool,script],{encoding:"utf8"}),answer=JSON.parse(run.stdout);
  expect(answer.reason,run.stderr).toBeNull();
  for(const [way,code] of Object.entries(answer.rows))expect(code,way).not.toBe(0);
  expect([existsSync(log),answer.ps,answer.plain]).toEqual([false,0,0]);
  expect([spawnSync(script).status,existsSync(log)]).toEqual([0,true]);
  const oracle=spawnSync("/usr/bin/sandbox-exec",["-p",kernelProfileV1([tool]),script],{encoding:"utf8"});
  if(!oracle.stderr.includes("sandbox_apply"))expect(oracle.status).toBe(126);
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test.skipIf(process.platform==="win32")("the command line names every test file, not only the first",()=>{
 const root=mkdtempSync(join(tmpdir(),"kernel-line-")),files=["🧪️a.test.ts","🧪️b.test.ts"].map(name=>join(root,name));
 try{
  for(const file of files)writeFileSync(file,`import {test} from 'bun:test';test('x',()=>{});`);
  const preload=join(root,"preload.ts");writeFileSync(preload,`import {commandLineV1} from ${JSON.stringify(join(import.meta.dir,"../🟦️.ts"))};console.log("LINE "+commandLineV1());`);
  const line=spawnSync(process.execPath,["test","--preload",preload,...files.map(file=>"./"+basename(file))],{cwd:root,encoding:"utf8"}).stdout;
  for(const file of files)expect(line).toContain(basename(file).normalize("NFC"));
  expect(commandLineV1()).toContain("test");
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);

test("a process is confined unless its test brings a sandbox or an exception is switched on",()=>{
 const real=policy.exceptions.find(row=>row.environment!==undefined)!,own=policy.kernel.sandboxed[0]!;
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/🧪️tests/🟦️.ts"+" /x/last.test.ts",{})).toBe(true);
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/"+own+" /x/last.test.ts",{})).toBe(false);
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/"+real.test+" /x/last.test.ts",{})).toBe(true);
 expect(kernelGuardsV1("darwin","bun test /x/first.test.ts "+"/x/"+real.test+" /x/last.test.ts",real.environment)).toBe(false);
 expect(kernelGuardsV1("linux","bun test /x/first.test.ts "+"/x/🧪️tests/🟦️.ts"+" /x/last.test.ts",{})).toBe(false);
});

test("a guard that cannot be set says why in both languages, and an exempt process is not touched",async()=>{
 const said:string[]=[],base={platform:"darwin",line:()=>"bun test x",environment:{},say:(line:string)=>{said.push(line);}};
 expect(await guardServicesByKernelV1({...base,confine:async()=>"no library"})).toBe("missing");
 expect(said).toHaveLength(2);for(const line of said)expect(line).toContain("no library");
 expect(await guardServicesByKernelV1({...base,platform:"linux",confine:async()=>{throw Error("called");}})).toBe("exempt");
 expect(await confineProcessV1(policy.kernel.programs,"/semio-no-such-library.dylib")).toBeDefined();
});
''')
new(M+'🔒️kernel/🧪️tests/🚪️preload/🟦️.ts','''/** 🚪️ An ordinary test process is confined by the preload, its children too, and a child that loads the preload again stays silent. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {confineProcessV1,kernelRefusesV1} from "../../🟦️.ts";

test.skipIf(process.platform!=="darwin")("the kernel refuses the service manager to this process and to its children, and says nothing in them",async()=>{
 expect(kernelRefusesV1()).toBe(true);
 expect(await confineProcessV1()).toBeUndefined();
 const child=spawnSync(process.execPath,["-e",`const {guardServicesByKernelV1,kernelRefusesV1}=await import(${JSON.stringify(join(import.meta.dir,"../../🟦️.ts"))});console.log(await guardServicesByKernelV1(),kernelRefusesV1());`],{encoding:"utf8"});
 expect([child.stdout.trim(),child.stderr]).toEqual(["confined true",""]);
 expect(spawnSync("ps",["-p","1"]).status).toBe(0);
},30000);
''')
W='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/'
edit(W+'🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🟦️.ts',
 ('import {basename,dirname,join,sep} from "node:path";','import {basename,delimiter,dirname,join,sep} from "node:path";'),
 (' process.env.SEMIO_FLEET_ENTRY_DIR=entry;\n try{\n  const boot=meshBootStatusV1(meshPlatformV1(),now);\n  expect(boot.facts)',' const path=process.env["PATH"];process.env["PATH"]=`${stubLaunchctl(temporary()).bin}${delimiter}${path}`;\n process.env.SEMIO_FLEET_ENTRY_DIR=entry;\n try{\n  const boot=meshBootStatusV1(meshPlatformV1(),now);\n  expect(boot.facts)'),
 ('  expect(meshBootStatusV1(meshPlatformV1(),now).state).toBeNull();\n }finally{','  expect(meshBootStatusV1(meshPlatformV1(),now).state).toBeNull();\n }finally{process.env["PATH"]=path;'),
 ('environment={...process.env,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};\n mkdirSync(entry,{recursive:true});mkdirSync(directory,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree:join(home,"wt"),bootVersion:34}));\n writeFileSync(join(entry,"stall.json")','environment={...process.env,PATH:`${stubLaunchctl(join(home,"service-manager")).bin}${delimiter}${process.env["PATH"]}`,HOME:home,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_DIR:directory,XDG_DATA_HOME:join(home,"nowhere")};\n mkdirSync(entry,{recursive:true});mkdirSync(directory,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,worktree:join(home,"wt"),bootVersion:34}));\n writeFileSync(join(entry,"stall.json")'))
json.dump({"version":1,"id":"kernel-guard-stage","lane":"agent","title":"On macOS the kernel refuses launchctl to every Bun test process and its children","after":["machine-guard-2-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
