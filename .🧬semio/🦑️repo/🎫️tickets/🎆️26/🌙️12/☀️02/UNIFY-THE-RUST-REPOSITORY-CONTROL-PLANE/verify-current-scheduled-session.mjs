import { strict as assert } from "node:assert";
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, parse, resolve } from "node:path";
import { fileURLToPath,pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";

const [root, actor, ajv] = process.argv.slice(2);
const work = resolve(root,"🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions");
const own=resolve(work,"🌿️current");
const mod=file=>import(pathToFileURL(file).href);
const load=file=>JSON.parse(readFileSync(file,"utf8"));
const { default:Ajv }=await mod(ajv);
const { currentAgentSessionV1, resetAgentSessionsV1, findAgentSessionWorktreeV1, agentSessionEnvironmentV1 }=await mod(resolve(own,"🟦️.ts"));
const envKey="SEMIO_AGENT_SESSION_DIRECTORY";
const addressKey="SEMIO_AGENT_SESSION";
const definitions=load(resolve(own,"🧬️schema/🔣️.json")).definitions;
const validator=new Ajv({strict:true});
const valid=kind=>validator.compile({definitions,$ref:"#/definitions/"+kind});
const basePath=resolve(dirname(fileURLToPath(import.meta.url)),"🗑️generated/art");
mkdirSync(basePath,{recursive:true});
const scratch=mkdtempSync(resolve(basePath,"session-"));
const rows=load(resolve(own,"🧪️tests/🔣️.json"));
const discovery=load(resolve(own,"🧪️tests/discovery.json"));
const output=[];

function collect(row){
  return {agentId:row.agent.id,address:agentSessionEnvironmentV1(row)[addressKey],
    weight:row.budget.weight,environment:agentSessionEnvironmentV1(row)};
}
function retained(environment,cwd){
  const before=process.cwd();
  try{
    process.chdir(cwd);
    return collect(currentAgentSessionV1({environment}));
  }finally{process.chdir(before);}
}
function native(mode,environment,cwd){
  const command=spawnSync(actor,["--exact","sessions::current::scheduled_session_probe_fixture","--nocapture"],{
    encoding:"utf8",timeout:12000,env:{...process.env,SEMIO_SCHEDULED_SESSION_PROBE:JSON.stringify({environment,cwd,repeatAfterRemoval:mode==="cache"})}
  });
  assert.equal(command.status,0,JSON.stringify({state:command.status,stdout:command.stdout,stderr:command.stderr}));
  const prefix="scheduled-session=";
  const line=command.stdout.split("\n").find(line=>line.startsWith(prefix));
  assert.ok(line,command.stdout);
  return JSON.parse(line.slice(prefix.length));
}
function prepared(gate,entry,mode,cwd){
  const environment={...entry,[envKey]:gate};
  if(mode==="read-only"){writeFileSync(gate,"blocked");return environment;}
  if(mode==="inherit"){
    const anchor=currentAgentSessionV1({environment,worktree:resolve(cwd,"stored-owner"),agent:"anchor",weight:7});
    environment[addressKey]=agentSessionEnvironmentV1(anchor)[addressKey];
    resetAgentSessionsV1();
  }
  return environment;
}
try{
  const validateDiscovery=valid("Discovery"),validateCase=valid("Case"),validateResult=valid("Result");
  for(const row of discovery){
    assert.equal(validateDiscovery(row),true,JSON.stringify(validateDiscovery.errors));
    const present=new Set(row.markers.map(path=>resolve(scratch,path)));
    assert.equal(findAgentSessionWorktreeV1(resolve(scratch,row.cwd),path=>present.has(path)),
      row.expected===null?undefined:resolve(scratch,row.expected),row.cwd);
  }
  for(const row of rows) assert.equal(validateCase(row),true,JSON.stringify(validateCase.errors));
  const all=[...rows,{name:"same-process cache survives external retirement",kind:"cache",environment:{SEMIO_AGENT:"cached"},agentId:"cached",weight:1},
    {name:"no overriding address or configured client",kind:"ancestry",environment:{}}];
  for(const [index,row] of all.entries()){
    resetAgentSessionsV1();
    const bag=resolve(scratch,String(index));
    mkdirSync(bag);
    const cwd=["zero","ancestry"].includes(row.kind)?parse(scratch).root:resolve(bag,"workspace/nested");
    mkdirSync(cwd,{recursive:true});
    const oldEnv=prepared(resolve(bag,"old"),row.environment,row.kind,cwd);
    const newEnv=prepared(resolve(bag,"new"),row.environment,row.kind,cwd);
    const expected=retained(oldEnv,cwd);
    if(row.kind==="cache"){
      const [tree,id]=expected.address.split(".");
      rmSync(resolve(oldEnv[envKey],tree,id+".json"));
      assert.deepEqual(retained(oldEnv,cwd),expected);
    }
    const observed=native(row.kind,newEnv,cwd);
    assert.equal(validateResult(observed),true,JSON.stringify(validateResult.errors));
    assert.deepEqual(observed,expected,row.name);
    if(row.agentId) assert.deepEqual([observed.agentId,observed.weight],[row.agentId,row.weight],row.name);
    if(row.kind==="inherit"){
      assert.equal(observed.address,newEnv[addressKey]);
      const tree=observed.address.split(".")[0];
      assert.equal(readdirSync(resolve(newEnv[envKey],tree)).filter(name=>name.endsWith(".json")).length,1);
    }
    output.push({case:row.kind,agentId:observed.agentId,weight:observed.weight});
  }
  console.log(JSON.stringify({physical:output,discovery:discovery.length}));
}finally{rmSync(scratch,{recursive:true,force:true});}
