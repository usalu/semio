"""🔐️ Builds `stage-runs-cannot-write-to-live-stage`: in a test copy the kernel refuses every test process and everything it starts to write below the live checkout, apart from its `.cache`, whose package store stays closed. With `red` it builds the check-only stage: the new copy test on live's sources. Usage (under no-write-to-live.sh): python3 -I kernel-lock-stage.py [red]"""
import hashlib,json,os,shutil,sys
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');RED=sys.argv[1:]==['red']
N='kernel-lock-red-CHECK-ONLY-stage' if RED else 'stage-runs-cannot-write-to-live-stage';S=H+N+'/';bases={}
F='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🚧️fence/';K=F+'🧯️machine-commands/🔒️kernel/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.lexists(R+p),p;bases[p]=None;put(p,t)
def edit(p,*pairs):
    b=open(R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
new(K+'🔏️live-writes/🧪️tests/🪟️copy.test.ts','''/** 🪟️ In a test copy of the checkout, a program started by a test cannot open a live file for writing, by no link either, while the live `.cache` stays open. The attempt opens for appending and writes nothing, so it changes no file where it succeeds. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,realpathSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {repositoryCheckoutRootV1} from "../../../../../🧭️root/🟦️.ts";

const checkout=realpathSync(repositoryCheckoutRootV1(import.meta.dir)!),state=process.env.SEMIO_MACHINE_STATE_DIRECTORY,copy=process.platform==="darwin"&&existsSync(join(checkout,".land-overlay"));
const opens=(file:string):boolean=>{expect(existsSync(file),file).toBe(true);return spawnSync("/bin/sh",["-c",': >> "$1"',"sh",file],{stdio:"ignore"}).status===0;};

test.skipIf(!copy)("a shell started by a test of a copy opens no live file and no installed package for writing, but the live cache",()=>{
 expect(basename(state??"")).toBe(".cache");
 const live=realpathSync(dirname(state!));
 expect(live).not.toBe(checkout);
 expect({source:opens(join(live,"package.json")),installed:opens(join(checkout,"node_modules/typescript/package.json")),cache:opens(join(live,".cache/.metadata_never_index"))}).toEqual({source:false,installed:false,cache:true});
});
''')
if not RED:
    new(K+'🔏️live-writes/🔣️.json',json.dumps({"description":"What a test process of a copy of the checkout may not write below the live checkout: everything, except the parts in open, of which the parts in closed stay shut (the last rule wins). A copy is a checkout whose root holds the marker. Apart from ../../🔣️.json because native programs may embed that file.","marker":".land-overlay","state":"SEMIO_MACHINE_STATE_DIRECTORY","stateFolder":".cache","open":[".cache"],"closed":[".cache/b/d"]},ensure_ascii=False,indent=2)+'\n')
    new(K+'🔏️live-writes/🟦️.ts','''/** 🔏️ The kernel's refusal of writes below the live checkout for the tests of a copy of it, by whatever link, and for every program they start. */
import {existsSync,realpathSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import policy from "./🔣️.json" with {type:"json"};

const subpath=(...parts:string[]):string=>`(subpath ${JSON.stringify(join(...parts))})`;
/** 📜️ The rules that close the checkout `live`, given by its real path; none without one. */
export const liveWriteRulesV1=(live?:string):string=>live===undefined?"":`(deny file-write* ${subpath(live)})(allow file-write* ${policy.open.map(part=>subpath(live,part)).join(" ")})(deny file-write* ${policy.closed.map(part=>subpath(live,part)).join(" ")})`;

/** 🧭️ The live checkout whose copy `checkout` is, by its real path: named by the state folder of the environment; `undefined` for a checkout that is no copy or is its own live one. */
export function liveRootOfCopyV1(checkout:string|null,environment:Readonly<Record<string,string|undefined>>=process.env):string|undefined{
 const state=environment[policy.state];
 if(checkout===null||!state||basename(state)!==policy.stateFolder||!existsSync(join(checkout,policy.marker)))return undefined;
 const live=realpathSync(dirname(state));
 return live===realpathSync(checkout)?undefined:live;
}
''')
    new(K+'🔏️live-writes/🧪️tests/🔣️.json',json.dumps({"description":"Attempts of a confined process in a folder that holds a live checkout and a copy with links into it: the shell command and whether it succeeds.","cases":[
     {"name":"append to a source","command":": >> live/src/a","open":False},{"name":"new file through a link of the copy","command":": > copy/src/new","open":False},{"name":"installed package","command":": >> copy/node_modules/p","open":False},{"name":"rename the package store","command":"mv live/.cache/b/d live/.cache/b/dd","open":False},{"name":"move a source out","command":"mv live/src/a copy/moved","open":False},{"name":"second name of a source","command":"ln live/src/a copy/second && echo z >> copy/second","open":False},{"name":"rename the checkout","command":"mv live elsewhere","open":False},{"name":"change rights","command":"chmod 700 live/src/a","open":False},{"name":"another program","command":"python3 -c \"open('live/src/a','a')\"","open":False},
     {"name":"run folder of the cache","command":": > live/.cache/f/x","open":True},{"name":"unit cache","command":": > live/.cache/b/n/x","open":True},{"name":"own file of the copy","command":": > copy/own","open":True},{"name":"beside the checkout","command":": > beside","open":True}]},ensure_ascii=False,indent=1)+'\n')
    new(K+'🔏️live-writes/🧪️tests/🔬️confined.ts','''/** 🔬️ Confines itself for the live checkout it is given and runs every command. Usage: bun 🔬️confined.ts <live> <commands as JSON> */
import {confineProcessV1} from "../../🟦️.ts";
const [live,commands]=process.argv.slice(2) as [string,string],reason=await confineProcessV1(undefined,undefined,live);
console.log(JSON.stringify({reason:reason??null,open:(JSON.parse(commands) as string[]).map(command=>Bun.spawnSync(["/bin/sh","-c",command],{stdout:"ignore",stderr:"ignore"}).exitCode===0)}));
''')
    edit(K+'🟦️.ts',
     ('import policy from "../🔣️.json" with {type:"json"};','import policy from "../🔣️.json" with {type:"json"};\nimport {liveWriteRulesV1} from "./🔏️live-writes/🟦️.ts";'),
     ('/** 📜️ The profile: everything is allowed except starting `programs`;','/** 📜️ The profile: everything is allowed except starting `programs` and, for a copy, writing below its checkout `live`;'),
     ('(programs:readonly string[]=policy.kernel.programs):string=>`(version 1)','(programs:readonly string[]=policy.kernel.programs,live?:string):string=>`(version 1)'),
     ('(literal "/bin/ps"))`;','(literal "/bin/ps"))${liveWriteRulesV1(live)}`;'),
     ('library="/usr/lib/libsandbox.1.dylib"):','library="/usr/lib/libsandbox.1.dylib",live?:string):'),
     ('Buffer.from(kernelProfileV1(programs)+"\\0")','Buffer.from(kernelProfileV1(programs,live)+"\\0")'),
     ('confine?:()=>Promise<string|undefined>;say?','live?:string;confine?:(live?:string)=>Promise<string|undefined>;say?'),
     ('await (ports.confine??confineProcessV1)()','await (ports.confine??(live=>confineProcessV1(undefined,undefined,live)))(ports.live)'))
    edit(K+'🧪️tests/🟦️.ts',
     ('import policy from "../../🔣️.json" with {type:"json"};','import policy from "../../🔣️.json" with {type:"json"};\nimport attempts from "../🔏️live-writes/🧪️tests/🔣️.json" with {type:"json"};\nimport writes from "../🔏️live-writes/🔣️.json" with {type:"json"};\nimport {liveRootOfCopyV1,liveWriteRulesV1} from "../🔏️live-writes/🟦️.ts";'),
     ('import {chmodSync,existsSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";','import {chmodSync,existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";'),
     ('test.skipIf(process.platform==="win32")("the command line names','''const twins=(root:string):string=>{
 const live=join(root,"live");
 for(const folder of ["src",".cache/f",".cache/b/d",".cache/b/n"])mkdirSync(join(live,folder),{recursive:true});
 mkdirSync(join(root,"copy"));writeFileSync(join(live,"src/a"),"a");writeFileSync(join(live,".cache/b/d/p"),"p");
 symlinkSync(join(live,"src"),join(root,"copy/src"));symlinkSync(join(live,".cache/b/d"),join(root,"copy/node_modules"));
 return live;
};

test.skipIf(process.platform!=="darwin")("a confined test of a copy, and what it starts, writes below the live checkout only into its cache, as the system's own sandbox tool judges too",()=>{
 const own=realpathSync(mkdtempSync(join(tmpdir(),"kernel-live-"))),other=realpathSync(mkdtempSync(join(tmpdir(),"kernel-live-"))),expected=attempts.cases.map(row=>[row.name,row.open]);
 try{
  const live=twins(own),run=spawnSync(process.execPath,[join(import.meta.dir,"../🔏️live-writes/🧪️tests/🔬️confined.ts"),live,JSON.stringify(attempts.cases.map(row=>row.command))],{cwd:own,encoding:"utf8"}),answer=JSON.parse(run.stdout) as {reason:string|null;open:boolean[]};
  expect(answer.reason,run.stderr).toBeNull();
  expect(attempts.cases.map((row,index)=>[row.name,answer.open[index]])).toEqual(expected);
  expect(readFileSync(join(live,"src/a"),"utf8")).toBe("a");
  const judged=twins(other),profile="(version 1)(allow default)"+liveWriteRulesV1(judged),probe=spawnSync("/usr/bin/sandbox-exec",["-p",profile,"/usr/bin/true"],{encoding:"utf8"});
  if(!probe.stderr.includes("sandbox_apply"))expect(attempts.cases.map(row=>[row.name,spawnSync("/usr/bin/sandbox-exec",["-p",profile,"/bin/sh","-c",row.command],{cwd:other,stdio:"ignore"}).status===0])).toEqual(expected);
 }finally{for(const root of [own,other])rmSync(root,{recursive:true,force:true});}
},60000);

test("only a marked copy whose environment names the state of another checkout has a live checkout to close",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"kernel-copy-")));
 try{
  const live=join(root,"live"),copy=join(root,"copy");mkdirSync(live);mkdirSync(copy);symlinkSync(live,join(root,"alias"));
  const environment={[writes.state]:join(root,"alias",writes.stateFolder)};
  expect(liveRootOfCopyV1(copy,environment)).toBeUndefined();
  writeFileSync(join(copy,writes.marker),"{}");writeFileSync(join(live,writes.marker),"{}");
  expect(liveRootOfCopyV1(copy,environment)).toBe(live);
  expect([liveRootOfCopyV1(live,environment),liveRootOfCopyV1(null,environment),liveRootOfCopyV1(copy,{}),liveRootOfCopyV1(copy,{[writes.state]:join(root,"elsewhere")})]).toEqual([undefined,undefined,undefined,undefined]);
  expect(liveWriteRulesV1()).toBe("");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform==="win32")("the command line names'''),
     ('expect(await guardServicesByKernelV1({...base,platform:"linux"','const asked:(string|undefined)[]=[];expect(await guardServicesByKernelV1({...base,live:"/live",confine:async live=>{asked.push(live);return undefined;}})).toBe("confined");expect(asked).toEqual(["/live"]);\n expect(await guardServicesByKernelV1({...base,platform:"linux"'))
    p='tree/'+K+'🧪️tests/🟦️.ts';t=open(S+p,encoding='utf8').read().replace('mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync}','mkdtempSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync}');open(S+p,'w',encoding='utf8').write(t)
    edit(F+'📜️script.ts',
     ('import {guardServicesByKernelV1} from "./🧯️machine-commands/🔒️kernel/🟦️.ts";','import {guardServicesByKernelV1} from "./🧯️machine-commands/🔒️kernel/🟦️.ts";\nimport {liveRootOfCopyV1} from "./🧯️machine-commands/🔒️kernel/🔏️live-writes/🟦️.ts";'),
     ('private repositories below `.cache/test-sandbox` stay open. */','private repositories below `.cache/test-sandbox` stay open. In a copy of the checkout the kernel closes the live one as well, for every program a test starts. */'),
     ('const checkout=repositoryCheckoutRootV1(import.meta.dir);','const checkout=repositoryCheckoutRootV1(import.meta.dir),live=liveRootOfCopyV1(checkout);'),
     ('await guardServicesByKernelV1();','await guardServicesByKernelV1({...live===undefined?{}:{live}});'))
json.dump({"version":1,"id":N,"lane":"agent","title":"Check only: a copy can write to live" if RED else "Tests of a copy cannot write to the live checkout","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(N,len(bases),'files, longest path',max(len(R+p) for p in bases))
