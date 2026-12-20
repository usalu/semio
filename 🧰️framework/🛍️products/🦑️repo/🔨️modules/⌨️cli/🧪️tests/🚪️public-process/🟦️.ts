import mcpPort from "./mcp-port.json" with {type:"json"};
import serveLocalProfile from "./serve-local-profile.json" with {type:"json"};
import dryRun from "./mcp-dry-run.json" with {type:"json"};
import microCommitFixture from "../../../📚️library/🎛️commands/📝️commit/🔀️run-commit/🧪️tests/🔣️.json" with {type:"json"};
import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {createInterface} from "node:readline";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const delivered=join(dirname(import.meta.path),"native-repo-probe.exe");
const program=existsSync(delivered)?delivered:Bun.which("repo");
const root=process.env.SEMIO_WORKSPACE_ROOT??process.cwd();
const environment={...process.env,SEMIO_WORKSPACE_ROOT:root,SEMIO_LANGUAGE:"en"};

function launch(args:readonly string[],input?:string):string{
 if(program===null)throw Error("Repo launcher not found");
 const proc=Bun.spawnSync([program,...args],{cwd:root,env:environment,stdin:input===undefined?"ignore":Buffer.from(input),stdout:"pipe",stderr:"pipe",timeout:15_000});
 expect(proc.exitCode,proc.stderr.toString()).toBe(0);
 return proc.stdout.toString();
}


for(const row of serveLocalProfile.cases)test(`local serve ${row.id} runs before mesh startup`,()=>{
 if(program===null)throw Error("Repo launcher not found");
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"serve-door-")),selected=join(scratch,"repo"),state=join(scratch,"state");
 try{
  mkdirSync(selected);
  writeFileSync(join(selected,"package.json"),JSON.stringify({workspaces:[]}));
  writeFileSync(join(selected,"📋️project.json"),"{}");
  const child=Bun.spawnSync([program,"--repo",selected,"serve",...row.args],{
   cwd:selected,env:{...environment,SEMIO_WORKSPACE_ROOT:selected,SEMIO_MACHINE_STATE_DIRECTORY:state,SEMIO_REPO_PROFILE:"json",SEMIO_REPO_SELF_REINSTALL:"off",SEMIO_REPO_SEAL:"sealed"},
   stdin:"ignore",stdout:"pipe",stderr:"pipe",timeout:5000,
  });
  const errors=child.stderr.toString();
  expect(child.exitCode,errors).toBe(row.exit);
  const trace=errors.split("\n").filter(line=>line.startsWith("{")).map(line=>JSON.parse(line)).find(result=>Array.isArray(result.rows));
  expect(trace,errors).toBeDefined();
  const phases=trace.rows.map((frame:{phase:string})=>frame.phase);
  for(const phase of serveLocalProfile.required)expect(phases).toContain(phase);
  for(const phase of serveLocalProfile.forbidden)expect(phases).not.toContain(phase);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

test("the public native launcher handles help, version and a child process",()=>{
 expect(launch(["mcp","--dry-run"])).toBe("");
 expect(launch(["--help","--language=en"])).toContain("Usage:");
 expect(launch(["--version","--language=de"])).toContain("Launcher");
 expect(launch(["tools","exec","--light","bun","--","-e","process.stdout.write('native child')"])).toBe("native child");
});

test("the public native launcher routes micro-commit to its workflow",()=>{
 if(program===null)throw Error("Repo launcher not found");
 const child=Bun.spawnSync([program,"micro-commit","prepare-commit-msg"],{cwd:root,env:environment,stdin:"ignore",stdout:"pipe",stderr:"pipe",timeout:15_000});
 expect(child.exitCode,child.stderr.toString()).toBe(1);
 expect(child.stdout.toString()).toBe("");
 expect(child.stderr.toString()).toBe("");
});

test.skipIf(process.platform==="win32")("micro-commit reads piped bullets when stdout is a terminal",()=>{
 if(program===null)throw Error("Repo launcher not found");
 const python=Bun.which("python3")??Bun.which("python");
 if(python===null)throw Error("Python is required for the terminal oracle");
 const child=Bun.spawnSync([python,fileURLToPath(new URL("./micro-commit-pty.py",import.meta.url)),program,root],{cwd:root,env:environment,stdin:Buffer.from(JSON.stringify(microCommitFixture)),stdout:"pipe",stderr:"pipe",timeout:90_000});
 expect(child.exitCode,child.stderr.toString()).toBe(0);
},100_000);

test("MCP dry-run initializes the workspace before exiting without protocol output",()=>{
 if(program===null)throw Error("Repo launcher not found");
 for(const prefix of dryRun.prefixes)for(const profile of dryRun.profiles){
  const child=Bun.spawnSync([program,...prefix,"mcp",profile,"--dry-run"],{cwd:root,env:{...environment,SEMIO_REPO_PROFILE:"json"},stdin:"ignore",stdout:"pipe",stderr:"pipe",timeout:15_000});
  expect(child.exitCode,child.stderr.toString()).toBe(0);
  expect(child.stdout.toString()).toBe("");
  const reports=child.stderr.toString().split("\n").filter(line=>line.startsWith("{")).map(line=>JSON.parse(line));
  expect(reports.some(report=>Array.isArray(report.rows)&&report.rows.some((row:{phase?:string})=>row.phase===dryRun.phase))).toBe(true);
 }
});

test("every public MCP route exposes the same complete paginated workspace catalogue",async()=>{
 if(program===null)throw Error("Repo launcher not found");
 let reference:{tools:string[];resources:string[]}|undefined;
 for(const vector of mcpPort.arguments){
  const args=vector.map(word=>word.replace("{root}",root));
  const child=spawn(program,args,{cwd:root,env:environment,stdio:["pipe","pipe","inherit"]});
  const exit=new Promise<number|null>((resolve,reject)=>{child.once("error",reject);child.once("close",resolve);});
  const timer=setTimeout(()=>child.kill("SIGKILL"),15000);
  const responses=createInterface({input:child.stdout,crlfDelay:Infinity})[Symbol.asyncIterator]();
  let id=0;
  async function request(method:string,params:Record<string,unknown>){
   const current=++id;
   child.stdin.write(JSON.stringify({jsonrpc:"2.0",id:current,method,params})+"\n");
   for(;;){
    const row=await responses.next();
    if(row.done)throw Error(method+" ended before its response");
    const message=JSON.parse(row.value);
    if(message.id!==current)continue;
    if(message.error)throw Error(method+" "+JSON.stringify(message.error));
    return message.result;
   }
  }
  async function list(method:"tools"|"resources",field:"name"|"uri"){
   const names:string[]=[],seen=new Set<string>();
   let cursor:string|undefined;
   do{
    const page=await request(method+"/list",cursor===undefined?{}:{cursor});
    names.push(...page[method].map((row:Record<string,string>)=>row[field]));
    cursor=page.nextCursor;
    if(cursor!==undefined){
     expect(typeof cursor).toBe("string");
     expect(seen.has(cursor)).toBe(false);
     seen.add(cursor);
    }
   }while(cursor!==undefined);
   expect(new Set(names).size).toBe(names.length);
   return names.sort();
  }
  try{
   const initialized=await request("initialize",{protocolVersion:"2025-11-25",capabilities:{},clientInfo:{name:"native-public-process",version:"1"}});
   for(const name of mcpPort.capabilities)expect(initialized.capabilities[name],args.join(" ")).toBeDefined();
   child.stdin.write(JSON.stringify({jsonrpc:"2.0",method:"notifications/initialized"})+"\n");
   const tools=await list("tools","name"),resources=await list("resources","uri");
   for(const name of mcpPort.requiredTools)expect(tools).toContain(name);
   for(const uri of mcpPort.requiredResources)expect(resources).toContain(uri);
   if(reference)expect({tools,resources}).toEqual(reference);
   else reference={tools,resources};
   child.stdin.end();
   expect(await exit).toBe(0);
  }finally{
   if(child.exitCode===null&&child.signalCode===null)child.kill("SIGKILL");
   await exit.finally(()=>clearTimeout(timer));
  }
 }
},30000);

test("MCP rejects invalid locale and repository selectors before opening stdio",()=>{
 if(program===null)throw Error("Repo launcher not found");
 for(const vector of mcpPort.invalidArguments){
  const args=vector.map(word=>word.replace("{root}",root));
  const child=Bun.spawnSync([program,...args],{cwd:root,env:environment,stdin:"ignore",stdout:"pipe",stderr:"pipe",timeout:15_000});
  expect(child.exitCode,args.join(" ")).toBeGreaterThan(0);
  expect(child.stderr.toString()).toContain(vector.includes("--repo")?"--repo":"Unknown language");
  expect(child.stdout.toString()).toBe("");
 }
});

test("managed graph and source workers obey the same activation as the public command",()=>{
 if(program===null)throw Error("Repo launcher not found");
 const home=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"d"));
 try{
  const windows=process.platform==="win32",store=windows?join(home,"Semio","repo"):join(home,".local","share","semio","repo");
  const executable=windows?join(store,"bin","repo.exe"):join(home,".local","bin","repo");
  mkdirSync(store,{recursive:true});mkdirSync(dirname(executable),{recursive:true});copyFileSync(program,executable);
  writeFileSync(join(store,"dispatch.json"),JSON.stringify({version:1,digest:"a".repeat(64),generation:"b".repeat(64)}));
  for(const flag of ["--help","--project-build-graph-v1","--materialize-source-closure-v1"]){
   const response=Bun.spawnSync([executable,flag],{cwd:root,env:environment,stdin:Buffer.from("{}"),stdout:"pipe",stderr:"pipe",timeout:5000});
   expect(response.exitCode).toBe(2);expect(response.stderr.toString()).toContain("installation unavailable");expect(response.stdout.byteLength).toBe(0);
  }
 }finally{rmSync(home,{recursive:true,force:true});}
});
