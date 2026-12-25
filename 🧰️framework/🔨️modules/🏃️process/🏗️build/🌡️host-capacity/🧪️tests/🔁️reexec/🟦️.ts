/** 🔁️ Contract: the TypeScript client re-execs the original command line in the binary of the current generation exactly once, never when opted out, never without a published command line, and its protocol names equal those of the native door.
 * @see ../../🎫️gate/🔁️reexec/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {delimiter,join} from "node:path";
import {fileURLToPath} from "node:url";
import {followRepoInstallationEnvironmentV1,followRepoInstallationV1,hostInstallRootV1,hostReexecPlanV1,reexecOutdatedV1} from "../../🎫️gate/🔁️reexec/🟦️.ts";
import layouts from "./🧫️fixtures/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";
import native from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json";

const protocol=schema.definitions.Protocol.const,generation="a".repeat(64),root="/store",read=()=>JSON.stringify({generation});
const environment={[native.argvEnvironment]:JSON.stringify(["cargo","check"])};

test("the protocol names equal the native door's",()=>{
 expect(protocol.reexecEnvironment).toBe(native.attempted);
});

test("the plan runs the published command line in the current generation with the counter raised",()=>{
 const plan=hostReexecPlanV1(environment,root,()=>true,read)!;
 expect(plan.binary).toContain(generation);
 expect(plan.args).toEqual(["cargo","check"]);
 expect(plan.environment[protocol.reexecEnvironment]).toBe("1");
});

test("the loop guard, the opt-out, a missing command line and a missing binary give no plan",()=>{
 expect(hostReexecPlanV1({...environment,[protocol.reexecEnvironment]:"1"},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1({...environment,SEMIO_REPO_SELF_REINSTALL:"off"},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1({},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1({[native.argvEnvironment]:"[1]"},root,()=>true,read)).toBeUndefined();
 expect(hostReexecPlanV1(environment,root,()=>false,read)).toBeUndefined();
 expect(reexecOutdatedV1({},undefined)).toBeUndefined();
});

test("a plan runs to its end and returns the exit status of the new binary",()=>{
 const plan={binary:process.execPath,args:["-e","process.exit(7)"],environment:process.env};
 expect(reexecOutdatedV1(process.env,plan)).toBe(7);
});

test("the installation root of each platform follows the native door's layout",()=>{
 for(const row of layouts.cases)expect(hostInstallRootV1(row.platform as NodeJS.Platform,row.environment,row.home),row.name).toBe(row.root??undefined);
});

const followHere=(name:string)=>fileURLToPath(new URL("./🧫️follow/"+name,import.meta.url));

test("a PATH that pins a generation follows the installation, alike in TypeScript and the Python oracle",()=>{
 const cases=JSON.parse(readFileSync(followHere("cases.json"),"utf8")) as {name:string;platform:NodeJS.Platform;home:string;environment:Record<string,string>;present:string[];current:string;search:string;expected:string}[];
 const python=["python3","python"].find(name=>spawnSync(name,["-c","pass"]).status===0);
 if(python)expect(JSON.parse(spawnSync(python,["-I","-X","utf8",followHere("🐍️.py"),followHere("cases.json")],{encoding:"utf8"}).stdout)).toEqual(cases.map(row=>row.expected));
 for(const row of cases)expect(followRepoInstallationV1(row.search,row.platform,row.environment,row.home,path=>row.present.includes(path),()=>JSON.stringify({generation:row.current})),row.name).toBe(row.expected);
});

test.skipIf(process.platform==="win32")("a long-lived environment resolves the launcher installed at the time of each spawn",()=>{
 const home=mkdtempSync(join(tmpdir(),"follow-repo-"));
 try{
  const old=join(home,".local","share","semio","repo","g","a".repeat(64)),bin=join(home,".local","bin");
  const install=(directory:string,word:string):void=>{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"repo"),`#!/bin/sh\necho ${word}\n`);chmodSync(join(directory,"repo"),0o755);};
  install(old,"old");install(bin,"first");
  const environment=followRepoInstallationEnvironmentV1({PATH:[old,"/usr/bin","/bin"].join(delimiter)},process.platform,home),run=():string=>spawnSync("repo",[],{env:environment as NodeJS.ProcessEnv,encoding:"utf8"}).stdout.trim();
  expect(run()).toBe("first");
  install(bin,"second");
  expect(run()).toBe("second");
 }finally{rmSync(home,{recursive:true,force:true});}
});
