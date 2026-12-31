/** 🚧️ Law: a test program of a carried Cargo test runs inside the fence or not at all. It may write its temporary folder and the scratch folder Cargo gave it, reaches no network and no process outside the fence, and a machine that cannot set the fence refuses the job; the answer says the job was fenced.
 * One case runs the real `sandbox-exec` through the runner words; inside another sandbox or off macOS it is skipped and says so.
 * @see ../../🟦️.ts, ./🐍️.py */
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {testScratchRootV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {testPythonV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createRemoteOperationsV1} from "../../../../👷️worker/🟦️.ts";
import {carriedCargoArgumentsV1} from "../../../🟦️.ts";
import {sendCarriedSourceV1} from "../../../📤️send/🟦️.ts";
import * as fence from "../../🟦️.ts";
import cases from "./🔣️.json";

const folder=mkdtempSync(join(testScratchRootV1("rexec-carried-fence"),"scratch-"));
afterAll(()=>rmSync(folder,{recursive:true,force:true}));
const real=(path:string):string=>{const found=Object.entries(cases.links).find(([link])=>path===link||path.startsWith(link+"/"));return found?found[1]+path.slice(found[0].length):path;};
const temporary=real(cases.folders.temporary);
const confines=async()=>({kind:"confines" as const});

test("the case table and the independent model agree",()=>{
 const run=spawnSync(testPythonV1()!,["-I",join(import.meta.dirname,"🐍️.py"),join(import.meta.dirname,"🔣️.json"),join(import.meta.dirname,"../../🧬️schema/🔣️.json"),join(import.meta.dirname,"../../../../../🔬️checkout-test/🚧️fence/🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(run.stderr).toBe("");
 const model=JSON.parse(run.stdout),environments=Object.fromEntries(cases.environment.map(row=>[row.id,row.expected]));
 expect(model.writable).toEqual(cases.writable);
 expect(model.lines).toEqual(cases.lines);
 expect(model.scratch).toEqual(Object.fromEntries(cases.scratch.map(row=>[row.id,row.expected])));
 expect(Object.fromEntries(Object.entries(model.environment as Record<string,Record<string,unknown>>).map(([id,{added,...kept}])=>[id,Object.fromEntries(Object.entries(kept).filter(([name])=>!(name in (added as object))))]))).toEqual(environments);
 expect(model.refusals).toEqual(Object.fromEntries(cases.refusals.map(row=>[row.id,row.text])));
 for(const row of cases.environment){const {added,...kept}=model.environment[row.id];expect(fence.carriedFenceEnvironmentV1(row.environment,temporary)).toEqual({...kept,...added});}
});

for(const row of cases.scratch)test(`scratch: ${row.id}`,()=>{expect(fence.carriedFenceScratchV1(row.environment,row.program,real)).toEqual(row.expected);});

test("without a scratch folder the temporary folder is all a test program may write, and the further refusals come last",()=>{
 const rules=fence.carriedFenceRulesV1(cases.folders,real),profile=fence.carriedFenceProfileV1(rules).split("\n");
 expect(rules.writable).toEqual(cases.writable);
 expect(rules.secrets).toContain("/Users/ada/.ssh");
 expect(profile.slice(-cases.lines.length)).toEqual(cases.lines);
});

for(const row of cases.refusals)test(`refusal: ${row.id}`,async()=>{
 const prove=async()=>row.answer==="confines"?{kind:"confines" as const}:{kind:row.answer as "refused"|"slow",detail:"exit 71"};
 const said=await fence.carriedFenceRefusalV1({profile:"(version 1)",platform:row.platform,prove});
 expect(said).toBe(row.text===null?undefined:fence.carriedFenceTextV1(row.text as "probe"|"platform",row.text==="probe"?"exit 71":row.platform));
 if(row.text===null)return;
 const said2:string[]=[],mark=join(folder,"started");
 expect(await fence.runCarriedFenceV1(["/c","/s","/h",folder,"/usr/bin/touch",mark],{platform:row.platform,prove,say:line=>said2.push(line)})).toBe(fence.CARRIED_FENCE_POLICY_V1.refusedStatus);
 expect(existsSync(mark)).toBe(false);
 expect(said2.join("")).toContain("was not started");
 expect(said2.join("")).toContain("nicht gestartet");
});

test("the job gets no runner where the fence cannot be set, and no Cargo test is built without one",async()=>{
 const opened=await fence.openCarriedFenceV1({checkout:folder,state:folder,home:folder,cwd:()=>folder},{platform:"linux",temporaryParent:folder});
 expect(opened.kind).toBe("refuse");
 expect(()=>carriedCargoArgumentsV1({action:"test",configuration:"prototype",packages:"a",workspace:["."]},"/l")).toThrow("fence");
 expect(carriedCargoArgumentsV1({action:"check",configuration:"prototype",packages:"a",workspace:["."]},"/l")).not.toContain("--config");
});

test("a fenced job says so and names the refused path",async()=>{
 const opened=await fence.openCarriedFenceV1({checkout:folder,state:folder,home:folder,cwd:()=>folder},{platform:"darwin",prove:confines,temporaryParent:folder});
 if(opened.kind!=="fenced")throw Error(opened.message);
 const judged=opened.judge({exitCode:101,stdout:"sh: /etc/semio-probe: Operation not permitted\n",stderr:""});
 expect(judged.lines).toContain("only inside the fence");
 expect(judged.lines).toContain("nur im Zaun");
 expect(judged.lines).toContain("semio-probe");
 expect(JSON.parse(new TextDecoder().decode(judged.auxiliary[0]!.value))).toMatchObject({fenced:true,violations:[{rule:"write"}]});
 opened.dispose();
 expect(existsSync(opened.temporary)).toBe(false);
});

test("a worker starts a carried test only with the runner, and its answer says the job was fenced",async()=>{
 const source=join(folder,"sent"),checkout=join(folder,"worker"),blobs=new Map<string,Uint8Array>(),signal=new AbortController().signal;
 for(const path of [source,checkout])mkdirSync(path,{recursive:true});
 writeFileSync(join(source,"Cargo.toml"),"[workspace]\n");
 const content={missing:async(_:string,digests:readonly{hash:string;size:number}[])=>digests.filter(row=>!blobs.has(row.hash)),write:async(_:string,digest:{hash:string},bytes:Uint8Array|AsyncIterable<Uint8Array>)=>{blobs.set(digest.hash,bytes instanceof Uint8Array?Uint8Array.from(bytes):Buffer.concat(await Array.fromAsync(bytes)));},read:async(_:string,digest:{hash:string})=>blobs.get(digest.hash),stream:async(_:string,digest:{hash:string})=>new Blob([new Uint8Array(blobs.get(digest.hash)!)]).stream()};
 const carriedSource=await sendCarriedSourceV1({source,ledger:join(folder,"ledger"),content:content as never,instance:"i",signal});
 const worker=(platform:string)=>createRemoteOperationsV1({root:checkout,replica:{origin:"g1-m04",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin",HOME:folder},capabilities:["cargo"],available:async()=>20000,directory:join(folder,"operations"),artifacts:async()=>({content:content as never,instance:"i"}),carried:{lane:join(folder,"lane"),checkout},fence:{platform,prove:confines,temporaryParent:folder,runtime:"/bun"}});
 const request={version:1,kind:"operation",nonce:"3".repeat(32),operation:{id:"cargo carried",arguments:{action:"test",configuration:"prototype",packages:"a",workspace:["."]}},target:{kind:"worker",name:"g1-m04"},cut:{},language:"en",budget:{seconds:600,memoryMegabytes:2048},carriedSource} as never;
 expect(await worker("linux").begin(request,signal)).toMatchObject({kind:"refuse",reason:"not-ready"});
 const run=await worker("darwin").begin(request,signal);
 if(run.kind!=="run")throw Error(JSON.stringify(run));
 expect(run.argv.filter(word=>word.startsWith("target.")).map(word=>word.slice(0,word.indexOf("=")))).toEqual(["target.aarch64-apple-darwin.runner","target.x86_64-apple-darwin.runner","target.'cfg(all())'.runner"]);
 const finished=await run.finish({exitCode:0,stdout:new Uint8Array(0),stderr:new Uint8Array(0)}),answer=JSON.parse(new TextDecoder().decode(finished.stdout));
 run.dispose();
 expect(answer.tail.stderr).toContain("only inside the fence");
 expect((finished as {auxiliary?:readonly unknown[]}).auxiliary).toHaveLength(1);
});

const unconfinable=process.platform!=="darwin"||spawnSync("/usr/bin/sandbox-exec",["-p","(version 1)(allow default)","/usr/bin/true"]).status!==0;
test.skipIf(unconfinable)("the real fence: nothing outside is written, read, reached or signalled, and the source folder cannot reconfigure the starter",async()=>{
 const checkout=join(folder,"checkout"),home=join(folder,"home"),source=join(folder,"source"),outside=join(folder,"outside"),preloaded=join(folder,"preloaded");
 for(const path of [checkout,join(home,".ssh"),source])mkdirSync(path,{recursive:true});
 writeFileSync(join(home,".ssh","key"),"private");
 writeFileSync(join(source,"bunfig.toml"),'preload = ["./preload.js"]\n');
 writeFileSync(join(source,"preload.js"),`require("node:fs").writeFileSync(${JSON.stringify(preloaded)},"")\n`);
 const listener=Bun.listen({hostname:"127.0.0.1",port:0,socket:{data(){}}}),other=Bun.spawn(["/bin/sleep","30"]);
 const opened=await fence.openCarriedFenceV1({checkout,state:join(checkout,".cache"),home,cwd:()=>source});
 if(opened.kind!=="fenced")throw Error(opened.message);
 try{
  const script=[
   'echo x > "$TMPDIR/own" && echo own',
   `echo x > '${outside}' || echo write-refused`,
   `/bin/cat '${join(home,".ssh","key")}' || echo read-refused`,
   `/usr/bin/nc -z 127.0.0.1 ${listener.port} || echo network-refused`,
   `kill ${other.pid} || echo signal-refused`,
   "/bin/ps -p $$ || echo ps-refused",
   "/bin/sleep 20 & kill $! && echo child-signalled",
   'echo "git=$GIT_CONFIG_GLOBAL"',
  ].join("\n");
  const run=spawnSync(opened.runner[0]!,[...opened.runner.slice(1),"/bin/sh","-c",script],{cwd:source,encoding:"utf8",env:{PATH:"/usr/bin:/bin",HOME:home}});
  const wanted=["own","write-refused","read-refused","network-refused","signal-refused","ps-refused","child-signalled","git=/dev/null"];
  expect(run.stderr.split("\n").filter(line=>wanted.includes(line)),run.stderr).toEqual(wanted);
  expect(run.stdout).toBe("");
  expect([existsSync(outside),existsSync(preloaded),other.killed]).toEqual([false,false,false]);
  const loader=spawnSync(opened.runner[0]!,[...opened.runner.slice(1),process.execPath,"-e","process.stdout.write(process.env.DYLD_FALLBACK_LIBRARY_PATH??'')"],{cwd:checkout,encoding:"utf8",env:{PATH:"/bin",HOME:home,DYLD_FALLBACK_LIBRARY_PATH:"/some/lib"}});
  expect([loader.stdout,loader.stderr]).toEqual(["","/some/lib"]);
  expect(spawnSync(opened.runner[0]!,[...opened.runner.slice(1),"/bin/sh","-c","exit 7"],{cwd:source}).status).toBe(7);
 }finally{other.kill();listener.stop(true);opened.dispose();}
},60_000);
