/** 🪪 Exercise both launchers against Bun's resident service and capability registry. */
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const checkout=process.env.SEMIO_WORKSPACE_ROOT;
const ticket=fileURLToPath(new URL(".",import.meta.url));
const build=join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const resident=join(build,"🏡️resident");
const code=path=>pathToFileURL(join(resident,path)).href;
const {createResidentServiceV1}=await import(code("🏛️service/🟨️.mjs"));
const {forwardCommandV1}=await import(code("🚪️client/🟨️.mjs"));
const {mintCapabilityV1}=await import(code("📨️protocol/🔑️capability/🟨️.mjs"));
const {endpointsV1}=await import(code("📨️protocol/📍️endpoint/🟨️.mjs"));
const store=await import(pathToFileURL(join(checkout,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts")).href);
const binaries=process.argv.slice(2).map(binary=>resolve(binary));
const cleanEnv=Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_")&&!["CODEX_THREAD_ID","CLAUDE_CODE_SESSION_ID"].includes(name)));

for(const [index,binary] of binaries.entries()) {
 const work=mkdtempSync(join(ticket,"🗑️generated","credential-"));
 const root=join(work,"r");
 mkdirSync(join(root,"pkgs","fixture"),{recursive:true});
 writeFileSync(join(root,"package.json"),'{"workspaces":[]}');
 writeFileSync(join(root,"📋️project.json"),"{}");
 symlinkSync(join(checkout,"🧰️framework"),join(root,"🧰️framework"),"dir");
 process.chdir(root);
 const environment={...cleanEnv,XDG_RUNTIME_DIR:"x",SEMIO_AGENT_SESSION_DIRECTORY:join(work,"registry"),SEMIO_WORKSPACE_ROOT:root,SEMIO_LANGUAGE:"en"};
 const runtime=endpointsV1(root,environment,process.platform);
 const owner={name:"fixture",root:"pkgs/fixture",deps:[],tasks:[{name:"build",command:["unused"],outputs:[]}]};
 const calls=[];
 const ports={
   graph:{load:async()=>({generation:1,owners:[owner],env:{paths:[],prefixes:[]}}),environmentDigest:async()=>"salt",listing:async()=>({directories:[],members:[]})},
   execution:{async run({id,client,env,onSpawn,onOutput}) { calls.push({id,client,env}); onSpawn?.(); await onOutput("stdout","authorized fixture\n"); return {exit:0}; }},
   custody:{acquire:async()=>{},release:async()=>{}}
 };
 const service=createResidentServiceV1({root,runtime,environment,ports,backend:"none",exclude:{rooted:[".git"],names:["node_modules"]},fenceDirectory:".semio-fence",implementation:"1".repeat(64),log:()=>{}});
 try {
  await service.start();
  const key=readFileSync(runtime.key);
  const admin=mintCapabilityV1(key,[]);
  const callAdmin=async(command,args)=>{
   let output="";
   const result=await forwardCommandV1({root,command,args,cwd:root,languages:["en"],cap:admin,environment,stdout:{write:chunk=>{output+=chunk;}},stderr:{write(){}}});
   assert.equal(result.exit,0,"resident administration refused");
   return output.trim();
  };
  const agent="delegate-"+index;
  const issued=await callAdmin("issue",["--agent",agent,"--classes","run","--for","fixture","--ttl","60"]);
  const registry=store.agentSessionStoreV1(environment.SEMIO_AGENT_SESSION_DIRECTORY,store.agentSessionWorktreeKeyV1(root));
  const row=store.listAgentSessionsV1(registry).find(candidate=>candidate.session.agent.id===agent);
  assert.ok(row);
  const address=store.agentSessionAddressV1(row.session);
  assert.ok(store.readAgentSessionTokenV1(registry,row.session.id)===issued,"issued credential not persisted");
  const launch=(target,additional={})=>new Promise((resolve,reject)=>{
   const child=spawn(binary,["run",target,"--service=auto"],{cwd:root,env:{...environment,SEMIO_AGENT_SESSION:address,...additional},stdio:["ignore","pipe","pipe"]});
   const timer=setTimeout(()=>{child.kill();reject(new Error("resident fixture timed out"));},4000);
   let stdout="",stderr="";
   child.stdout.on("data",chunk=>{stdout+=chunk;});
   child.stderr.on("data",chunk=>{stderr+=chunk;});
   child.on("error",reject);
   child.on("close",exit=>{clearTimeout(timer);resolve({exit,stdout,stderr});});
  });
  const cleanOutput=result=>{
   assert.ok(!result.stdout.includes(issued)&&!result.stderr.includes(issued),"issued credential escaped into output");
   return result;
  };
  const allowed=cleanOutput(await launch("fixture:build"));
  assert.equal(allowed.exit,0,allowed.stderr);
  assert.match(allowed.stdout,/authorized fixture/u);
  assert.equal(calls.length,1);
  assert.equal(calls[0].client.agent,agent);
  assert.ok(calls[0].client.token===issued,"execution port saw the wrong credential");
  assert.equal(calls[0].env.SEMIO_AGENT_SESSION,address);
  assert.ok(!Object.hasOwn(calls[0].env,"SEMIO_SERVICE_TOKEN"),"execution environment exposed token");

  const outside=cleanOutput(await launch("outside:build"));
  assert.equal(outside.exit,1,outside.stderr);
  assert.match(outside.stderr,/does not allow|capability/u);
  const narrower=mintCapabilityV1(key,[{k:"scope",v:["query"]},{k:"worktree",v:runtime.id},{k:"agent",v:agent}]);
  const explicit=cleanOutput(await launch("fixture:build",{SEMIO_SERVICE_TOKEN:narrower}));
  assert.equal(explicit.exit,1,explicit.stderr);
  assert.match(explicit.stderr,/does not allow/u);
  assert.ok(!explicit.stderr.includes(narrower)&&!explicit.stdout.includes(narrower),"explicit credential escaped into output");

  await callAdmin("revoke",[issued]);
  const revoked=cleanOutput(await launch("fixture:build"));
  assert.equal(revoked.exit,1,revoked.stderr);
  assert.match(revoked.stderr,/revoked/u);
  rmSync(join(registry.directory,row.session.id+".token"));
  const absent=cleanOutput(await launch("fixture:build"));
  assert.equal(absent.exit,1);
  assert.match(absent.stderr,/credentials are unavailable/u);
  assert.equal(calls.length,1,"a refused request executed a build");
  console.log(binary,"passed delegated run, project/explicit scope, revocation, and token removal");
 } finally {
  await service.stop("fixture");
  process.chdir(checkout);
  rmSync(work,{force:true,recursive:true});
 }
}
