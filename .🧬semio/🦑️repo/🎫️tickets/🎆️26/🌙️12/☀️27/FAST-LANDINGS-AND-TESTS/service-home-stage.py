import hashlib,json,os
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/service-home-stage/');W='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/';M=W+'🔁️replica/🧷️sidecars/🕸️mesh/';N=M+'🏠️account/'
os.makedirs(S+'base',exist_ok=True);bases={}
def edit(p,*pairs):
    b=open(R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:
        assert t.count(a)==1,(p,t.count(a),a[:80]);t=t.replace(a,c)
    put(p,t)
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):bases[p]=None;put(p,t)
new(N+'🟨️.mjs','''/** 🏠️ Services are registered only for the account's own home. launchd, the systemd user manager and the Windows task scheduler are one per user and know nothing of a redirected `HOME`: a test with a scratch home once put its definition in the place of the real mesh of the machine, which was gone for 14 hours (28 December 2026).
 * @see ./🧪️tests/🔣️.json @see https://keith.github.io/xcode-man-pages/launchctl.1.html @see https://www.freedesktop.org/software/systemd/man/latest/systemctl.html */
import {spawnSync} from "node:child_process";
import {existsSync,realpathSync} from "node:fs";
import {tmpdir,userInfo} from "node:os";
import {delimiter,isAbsolute,join,sep} from "node:path";

const CHANGING={
 launchctl:/^(?:bootstrap|bootout|load|unload|kickstart|enable|disable|remove|submit|start|stop|kill)$/u,
 systemctl:/^(?:enable|disable|start|stop|restart|try-restart|reload|reload-or-restart|daemon-reload|daemon-reexec|link|mask|unmask|edit|revert|kill|reset-failed)$/u,
 loginctl:/^(?:enable-linger|disable-linger)$/u,
 schtasks:/^\\/(?:create|delete|change|run|end)$/iu
};
const physical=path=>{try{return realpathSync(path);}catch{return path;}},below=(folder,path)=>path===folder||path.startsWith(folder+sep);
let known;

/** 🪪️ The home folder the account database names for this process, whatever `HOME` says; under Bun `os.homedir()` and `os.userInfo().homedir` both follow `HOME`, so macOS and Linux are asked. `undefined` when nobody answers, which is asked again the next time. On Windows it is what the runtime says. */
export function accountHomeV1(platform=process.platform){
 if(known!==undefined)return known;
 const ask={darwin:["/usr/bin/id",["-P"],8],linux:["getent",["passwd",String(process.getuid?.())],5]}[platform];
 const found=ask===undefined?userInfo().homedir:String(spawnSync(ask[0],ask[1],{encoding:"utf8",timeout:5000,windowsHide:true}).stdout??"").trim().split(":")[ask[2]];
 return found&&isAbsolute(found)?known=found:undefined;
}

/** 🔎️ Whether a command registers, removes, starts or stops a service; reading one does not. */
export const changesServiceV1=(command,args)=>{const rule=CHANGING[command.split(/[\\\\/]/u).at(-1).toLowerCase().replace(/\\.exe$/u,"")];return rule!==undefined&&args.some(word=>rule.test(word));};

/** 🛑️ Why a command may not run: it changes a service while `home` (or another folder the service would live in, with the account's own one as `account`) is not the account's, in English and German; `undefined` when it may. A program below the temporary folder is a test's stand-in and may, unless `temporary` is `null`: who writes a definition as well asks that way, since the real service manager reads the file later. When nobody can name the account, a change is refused as well. */
export function foreignServiceRefusalV1(command,args,home,ports={}){
 if(!changesServiceV1(command,args))return undefined;
 const {temporary=tmpdir(),path=process.env.PATH??""}=ports,account="account" in ports?ports.account:accountHomeV1();
 if(account!==undefined&&physical(home)===physical(account))return undefined;
 const program=isAbsolute(command)?command:path.split(delimiter).map(folder=>join(folder,command)).find(file=>existsSync(file));
 if(temporary!==null&&program!==undefined&&below(physical(temporary),physical(program)))return undefined;
 const line=[command,...args].join(" ").slice(0,200);
 if(account===undefined)return `Refused: ${line}: the home of this account could not be asked, and a service is registered only for it. / Abgelehnt: ${line}: Das Home dieses Kontos ließ sich nicht erfragen, und ein Dienst wird nur dafür eingerichtet.`;
 return `Refused: ${line}: the services of this account belong to ${account}, but this process works with ${home}. / Abgelehnt: ${line}: Die Dienste dieses Kontos gehören zu ${account}, dieser Prozess arbeitet aber mit ${home}.`;
}
''')
new(N+'🟨️.d.mts','''export function accountHomeV1(platform?:NodeJS.Platform):string|undefined;
export function changesServiceV1(command:string,args:readonly string[]):boolean;
export function foreignServiceRefusalV1(command:string,args:readonly string[],home:string,ports?:Readonly<{account?:string|undefined;temporary?:string|null;path?:string}>):string|undefined;
''')
ac,sc='/accounts/worker','/scratch/home'
C=[]
for cmd,args in [('launchctl',[v,'x']) for v in ('bootstrap','bootout','load','unload','kickstart','enable','disable')]+[('/bin/launchctl',['bootstrap','gui/501','x.plist']),('systemctl',['--user','enable','--now','x']),('/usr/bin/systemctl',['--user','restart','x']),('loginctl',['enable-linger','x']),('schtasks',['/Create','/F','/TN','x']),(chr(92).join(['C:','Windows','System32','schtasks.exe']),['/Run','/TN','x'])]:
    C+=[{"command":cmd,"args":args,"home":sc,"refused":True},{"command":cmd,"args":args,"home":ac,"refused":False}]
for cmd,args in [('launchctl',['print','gui/501/x']),('launchctl',['managername']),('systemctl',['--user','is-active','x']),('schtasks',['/Query','/TN','x']),('plutil',['-lint','x'])]:C.append({"command":cmd,"args":args,"home":sc,"refused":False})
new(N+'🧪️tests/🔣️.json',json.dumps({"version":1,"account":ac,"cases":C},ensure_ascii=False,indent=1)+chr(10))
new(N+'🧪️tests/🔬️probe.mjs','''/** 🔬️ Runs one command the way the mesh does with the home of this process, unless it is refused; `temporary` is a folder no program lies in, so the invented launchctl counts as the real one. Usage: <program> 🔬️probe.mjs <command> <argument>... */
import {spawnSync} from "node:child_process";
import {homedir} from "node:os";
import {foreignServiceRefusalV1} from "../🟨️.mjs";
const [command,...args]=process.argv.slice(2),refused=foreignServiceRefusalV1(command,args,homedir(),{temporary:"/semio-no-such-folder"});
if(refused===undefined)spawnSync(command,args);
console.log(JSON.stringify({refused:refused??null}));
''')
new(N+'🧪️tests/🟦️.ts','''/** 🧪️ Laws of the service home: the language-neutral cases, the account's home against Python's `pwd`, and a process with a redirected `HOME` that never reaches an invented `launchctl`, under Bun and Node. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {accountHomeV1,foreignServiceRefusalV1} from "../🟨️.mjs";

test("a command that changes a service is refused exactly when the home is not the account's",()=>{
 for(const row of fixture.cases){
  const refusal=foreignServiceRefusalV1(row.command,row.args,row.home,{account:fixture.account,path:""});
  expect(refusal!==undefined,JSON.stringify(row)).toBe(row.refused);
  if(refusal!==undefined){expect(refusal).toContain("Refused:");expect(refusal).toContain("Abgelehnt:");}
 }
});

test.skipIf(process.platform==="win32")("a redirected HOME never reaches the service manager, the account's home does, under every runtime",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"service-home-"))),bin=join(root,"bin"),log=join(root,"calls"),node=Bun.which("node");
 try{
  const account=spawnSync("python3",["-I","-c","import os,pwd;print(pwd.getpwuid(os.getuid()).pw_dir)"],{encoding:"utf8"}).stdout.trim();
  expect(accountHomeV1()).toBe(account);
  mkdirSync(bin);writeFileSync(join(bin,"launchctl"),`#!/bin/sh\\necho "$*" >> '${log}'\\n`);chmodSync(join(bin,"launchctl"),0o755);
  for(const runtime of [process.execPath,...node?[node]:[]])for(const command of ["launchctl",join(bin,"launchctl")])for(const home of [root,account]){
   rmSync(log,{force:true});
   const run=spawnSync(runtime,[join(import.meta.dir,"🔬️probe.mjs"),command,"bootstrap","gui/501","invented.plist"],{encoding:"utf8",env:{HOME:home,PATH:bin+":/usr/bin:/bin"}});
   expect(run.status,run.stderr).toBe(0);
   expect([JSON.parse(run.stdout).refused!==null,existsSync(log)],runtime+" "+command+" "+home).toEqual(home===root?[true,false]:[false,true]);
   if(home===account)expect(readFileSync(log,"utf8")).toBe("bootstrap gui/501 invented.plist\\n");
  }
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);

test("an account nobody can name refuses every change in both languages and still lets a service be read",()=>{
 for(const row of fixture.cases){
  const refusal=foreignServiceRefusalV1(row.command,row.args,fixture.account,{account:undefined,path:""}),changes=fixture.cases.some(other=>other.refused&&other.command===row.command&&other.args.join(" ")===row.args.join(" "));
  expect(refusal!==undefined,JSON.stringify(row)).toBe(changes);
  if(refusal!==undefined){expect(refusal).toContain("could not be asked");expect(refusal).toContain("ließ sich nicht erfragen");}
 }
});

test("a stand-in below the temporary folder may run with a redirected home",()=>{
 const root=mkdtempSync(join(tmpdir(),"service-home-"));
 try{
  writeFileSync(join(root,"launchctl"),"");
  const ask=(path:string)=>foreignServiceRefusalV1("launchctl",["kickstart","x"],root,{account:fixture.account,path});
  expect(ask(root)).toBeUndefined();
  expect(ask("/semio-no-such-folder")).toBeDefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
''')
new(N+'🧪️tests/🗂️directory/🟦️.ts','''/** 🗂️ The mesh installs no service for a foreign home nor, with the real home, for a foreign mesh directory (`SEMIO_FLEET_MESH_DIR`). The second is judged with invented accounts only: a run with the real home would write the real definition if it failed. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshDirectoryV1,meshPolicyV1,meshServiceRefusalV1} from "../../../🟨️.mjs";

test("the service is refused for a foreign home, a foreign directory and an unknown account, on every platform",()=>{
 const account="/accounts/worker";
 for(const platform of ["macos","linux","windows"] as const){
  const own=meshDirectoryV1({HOME:account},platform),ask=(directory:string,home:string)=>meshServiceRefusalV1(directory,platform,{home,account,path:""});
  expect(ask(own,account),platform).toBeUndefined();
  expect(ask("/scratch/mesh",account),platform).toContain("/scratch/mesh");
  expect(ask(own,"/scratch"),platform).toContain("/scratch");
  expect(meshServiceRefusalV1(own,platform,{home:account,account:undefined,path:""}),platform).toContain("could not be asked");
 }
});

test("an invented service manager first on PATH does not let a foreign directory through: the definition would stay behind for the real one",()=>{
 const account="/accounts/worker",root=mkdtempSync(join(tmpdir(),"mesh-directory-"));
 try{
  for(const name of ["launchctl","systemctl","schtasks"])writeFileSync(join(root,name),"");
  for(const platform of ["macos","linux","windows"] as const){
   expect(meshServiceRefusalV1(join(root,"mesh"),platform,{home:account,account,path:root}),platform).toContain("mesh");
   expect(meshServiceRefusalV1(meshDirectoryV1({HOME:account},platform),platform,{home:root,account,path:root}),platform).toBeDefined();
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin")("the outage of 28 December 2026: with a scratch home and the real launchd name nothing is written and an invented launchctl is never called",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"mesh-directory-"))),bin=join(root,"bin"),log=join(root,"calls"),mesh=join(import.meta.dir,"../../../🟨️.mjs");
 try{
  mkdirSync(bin);writeFileSync(join(bin,"launchctl"),`#!/bin/sh\\necho "$*" >> '${log}'\\n`);chmodSync(join(bin,"launchctl"),0o755);
  const run=spawnSync(process.execPath,["-e",`const m=await import(${JSON.stringify(mesh)});console.log(JSON.stringify(m.meshInstallServiceV1(${JSON.stringify(join(root,"mesh"))},"macos")));`],{encoding:"utf8",env:{HOME:root,PATH:bin+":/usr/bin:/bin",TMPDIR:"/semio-no-such-folder"}});
  expect(run.stdout,run.stderr).toContain("Refused");
  expect(run.stdout).toContain(meshPolicyV1.service.macos);expect(meshPolicyV1.service.macos).toBe("tech.semio.fleet.mesh");
  expect([existsSync(log),existsSync(join(root,"Library","LaunchAgents"))]).toEqual([false,false]);
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);
''')
edit(M+'🟨️.mjs',
 ('import {serviceReportV1} from "./🩺️service/🟨️.mjs";\n','import {serviceReportV1} from "./🩺️service/🟨️.mjs";\nimport {accountHomeV1,foreignServiceRefusalV1} from "./🏠️account/🟨️.mjs";\n'),
 ('const run=(command,args,timeout=30_000,env=process.env)=>spawnSync(command,args,{encoding:"utf8",timeout,windowsHide:true,env});','const run=(command,args,timeout=30_000,env=process.env)=>{const refused=foreignServiceRefusalV1(command,args,homedir());if(refused!==undefined)return{status:null,signal:null,stdout:"",stderr:refused};const ran=spawnSync(command,args,{encoding:"utf8",timeout,windowsHide:true,env});return{...ran,stdout:ran.stdout??"",stderr:ran.stderr??""};};'),
 (' const label=meshPolicyV1.service[platform],definition=meshServiceDefinitionV1(directory,platform),changed=',' const refused=meshServiceRefusalV1(directory,platform);\n if(refused!==undefined)return meshNoticeV1("mesh.service-failed",{service:meshPolicyV1.service[platform],error:refused});\n const label=meshPolicyV1.service[platform],definition=meshServiceDefinitionV1(directory,platform),changed='),
 ('/** 📥️ Installs (or refreshes) the mesh service when','/** 🛑️ Why the mesh service may not be installed for `directory`: this process works with a home, or `directory` is a mesh directory (`SEMIO_FLEET_MESH_DIR`), that is not the account\'s own; `undefined` when it may. The installed definition names the directory, so a foreign one under the real home takes the place of the real mesh just as well; a stand-in for the service manager changes nothing about that, because the installer writes the definition too. */\nexport function meshServiceRefusalV1(directory,platform=meshPlatformV1(),ports={}){\n const home=ports.home??homedir(),account="account" in ports?ports.account:accountHomeV1(),command={macos:"launchctl",linux:"systemctl",windows:"schtasks"}[platform],change=platform==="macos"?["bootstrap"]:platform==="linux"?["--user","enable"]:["/Create"];\n return foreignServiceRefusalV1(command,change,home,{...ports,temporary:null,account})??foreignServiceRefusalV1(command,change,directory,{...ports,temporary:null,account:account===undefined?undefined:meshDirectoryV1({HOME:account},platform)});\n}\n\n/** 📥️ Installs (or refreshes) the mesh service when'))
dm=M+'🟨️.d.mts'
dt=open(R+dm,encoding='utf8').read();ln=[l for l in dt.split('\n') if 'meshInstallServiceV1' in l or 'meshDirectoryV1' in l];print(ln)
if 'meshServiceRefusalV1' not in dt:edit(dm,(ln[0]+'\n',ln[0]+'\nexport function meshServiceRefusalV1(directory:string,platform?:"macos"|"linux"|"windows",ports?:Readonly<{home?:string;account?:string|undefined;path?:string}>):string|undefined;\n'))
T=W+'🗺️topology/🛠️service/🟦️.ts'
src=open(R+T,encoding='utf8').read();i=src.index('import {');
edit(T,(src[i:src.index('\n',i)+1],src[i:src.index('\n',i)+1]+'import {foreignServiceRefusalV1} from "../../🔁️replica/🧷️sidecars/🕸️mesh/🏠️account/🟨️.mjs";\n'),
 ('run:(command,args)=>{try{const outcome=spawnSync(','run:(command,args)=>{if(foreignServiceRefusalV1(command,args,home)!==undefined)return {status:null,stdout:""};try{const outcome=spawnSync('))
P=W+'👷️worker-status/📜️script.ts'
src=open(R+P,encoding='utf8').read();i=src.index('import {');
edit(P,(src[i:src.index('\n',i)+1],src[i:src.index('\n',i)+1]+'import {foreignServiceRefusalV1} from "../🔁️replica/🧷️sidecars/🕸️mesh/🏠️account/🟨️.mjs";\n'),
 ('run: (command, args, extra) => {const out = spawnSync(','run: (command, args, extra) => {const refused = foreignServiceRefusalV1(command, args, environment.HOME ?? homedir()); if (refused !== undefined) return {status: 1, stdout: "", stderr: refused}; const out = spawnSync('))
json.dump({"version":1,"id":"service-home-stage","lane":"agent","title":"Services are registered only for the account's own home","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
