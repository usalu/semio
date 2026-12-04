import {expect,test} from "bun:test";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";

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

test("the public native launcher handles help, version and a child process",()=>{
 expect(launch(["mcp","--dry-run"])).toBe("");
 expect(launch(["--help","--lang=en"])).toContain("Usage:");
 expect(launch(["--version","--lang=de"])).toContain("Launcher");
 expect(launch(["tools","exec","--light","bun","--","-e","process.stdout.write('native child')"])).toBe("native child");
});

test("the public launcher serves MCP through real stdio",()=>{
 const transport=[
  {jsonrpc:"2.0",id:1,method:"initialize",params:{protocolVersion:"2025-11-25",capabilities:{},clientInfo:{name:"native-public-process",version:"1"}}},
  {jsonrpc:"2.0",method:"notifications/initialized"},
  {jsonrpc:"2.0",id:2,method:"tools/list",params:{}},
 ].map(row=>JSON.stringify(row)+"\n").join("");
 const messages=launch(["mcp"],transport).trim().split("\n").map(line=>JSON.parse(line));
 expect(messages.find(row=>row.id===1)?.result?.capabilities?.tools).toBeDefined();
 const tools=messages.find(row=>row.id===2)?.result?.tools;
 expect(Array.isArray(tools)).toBe(true);
 expect(tools.length).toBeGreaterThan(0);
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
