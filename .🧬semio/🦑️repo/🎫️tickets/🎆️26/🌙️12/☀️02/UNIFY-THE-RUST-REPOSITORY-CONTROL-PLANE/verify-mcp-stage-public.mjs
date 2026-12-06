/** 🧰 Verify real MCP startup, structured Stage discovery and actual CLI dispatch. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createReadStream,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";

const [candidate,root,scratch,source=root] = process.argv.slice(2);
const digest=async path=>{
 const hash=createHash("sha256");
 for await(const bytes of createReadStream(path))hash.update(bytes);
 return hash.digest("hex");
};
const sha256=await digest(candidate);
assert.equal(sha256,process.env.SEMIO_PROOF_MCP_SHA256??sha256);
const modules=join(source,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const mcp=join(modules,"🔌️mcp");
const authored=path=>JSON.parse(readFileSync(join(mcp,path),"utf8"));
const contract=authored("🧬️schema/🏗️build-surface.json");
const policy=authored("🖼️assets/🏗️build-surface.json");
const neutral=authored("🧪️tests/🧫️fixtures/🏗️build-surface.json");
const ajv=new Ajv({strict:false});
const validatePolicy=ajv.compile({...contract,$ref:"#/$defs/Policy"});
assert.ok(validatePolicy(policy),JSON.stringify(validatePolicy.errors));
const production=join(modules,"📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts");
const {runStageCliV1,stageArgumentsV1}=await import(pathToFileURL(production).href);
const valid=neutral.vectors.filter(row=>row.valid&&["stage_lock","stage_cargo"].includes(row.tool));
for(const row of valid){
 const parsed=stageArgumentsV1(row.argv.slice(1));
 assert.equal(parsed.command,row.tool==="stage_lock"?"lock":"cargo");
 assert.equal(parsed.stage,row.arguments.stage);
 assert.equal(parsed.json,true);
 assert.equal(parsed.store,row.arguments.store);
 assert.equal(parsed.configuration,row.arguments.configuration);
 assert.deepEqual(parsed.files,row.arguments.args??[]);
}
console.log(JSON.stringify({policy:"ajv",productionReceiverVectors:valid.length}));
const place=mkdtempSync(join(scratch,"msc-"));
const absent=join(place,"absent Stage 🦑");
const empty=join(place,"empty Stage 🦑");
mkdirSync(empty);
const stageDocument=JSON.stringify({version:1,id:"empty-stage",lane:"MCP",title:"Real empty Stage",bases:{},deletes:[]});
writeFileSync(join(empty,"stage.json"),stageDocument);
const client=new Client({name:"stage-production-proof",version:"1.0.0"});
const env=Object.fromEntries(Object.entries(process.env).filter(([name,value])=>typeof value==="string"&&
 !["SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_WORKSPACE_ROOT","REPO_ROOT","SEMIO_REPO_BINARY"].includes(name)));
Object.assign(env,{SEMIO_LANGUAGE:"en",SEMIO_BUILD_SERVICE:"off",SEMIO_REPO_CHANGES:"off",SEMIO_OFFLOAD:"never"});
const transport=new StdioClientTransport({command:candidate,args:["mcp","--repo",root],cwd:root,env,stderr:"pipe"});
const listAll=async client=>{
 const tools=[];let cursor;
 do{const page=await client.listTools({cursor});tools.push(...page.tools);cursor=page.nextCursor;}while(cursor);
 return tools;
};
let notes="";
transport.stderr?.on("data",chunk=>notes+=chunk.toString());
try{
 const receiverSamples=[
  {tool:"stage_lock",operation:"lock",stage:empty,lang:"en",extra:[],code:0},
  {tool:"stage_lock",operation:"lock",stage:absent,lang:"en",extra:[],code:2,text:/No staged changeset/u},
  {tool:"stage_cargo",operation:"cargo",stage:absent,lang:"de",
   extra:["--configuration=prototype","--store=isolated","--","run","--","","two words"],code:2,text:/Kein Stage-Ordner/u},
 ];
 for(const {operation,stage,lang,extra,code,text} of receiverSamples){
  const stdout=[],stderr=[];
  assert.equal(await runStageCliV1(root,[operation,stage,"--json",...extra],{SEMIO_LANGUAGE:lang},
   line=>stdout.push(line),{notice:line=>stderr.push(line)}),code);
  if(text)assert.match(stderr.join("\n"),text);
  else assert.equal(JSON.parse(stdout.join("\n")).status,"passed");
 }
 console.log(JSON.stringify({physicalStageReceiverCases:receiverSamples.length}));
 await client.connect(transport);
 const tools=await listAll(client);
 const index=new Map(tools.map(tool=>[tool.name,tool]));
 for(const tool of ["stage_lock","stage_cargo"]){
  const actual=index.get(tool);
  assert.ok(actual,tool);
  assert.equal(actual.inputSchema.additionalProperties,false);
  assert.match(actual.description,/EN:.*\nDE:/u);
  const check=ajv.compile(actual.inputSchema);
  for(const test of neutral.vectors.filter(row=>row.tool===tool)){
   assert.equal(check(test.arguments),test.valid,test.id);
  }
 }
 const cargo=index.get("stage_cargo").inputSchema;
 assert.deepEqual(cargo.required,["args","stage"]);
 assert.deepEqual(cargo.properties.configuration.enum,["prototype","release"]);
 assert.deepEqual(cargo.properties.store.enum,["shared","isolated"]);
 assert.equal(cargo.properties.args.minItems,1);
 const resource=await client.readResource({uri:"repo://build-surface"});
 const listing=JSON.parse(resource.contents[0].text);
 assert.ok(listing.tools.some(row=>row.tool==="stage_cargo"));
 assert.ok(listing.tools.some(row=>row.tool==="stage_lock"));
 for(const {tool:name,operation,stage,lang,extra,code,text} of receiverSamples){
  const args={stage,language:lang,...operation==="cargo"?{store:"isolated",configuration:"prototype",args:["run","--","","two words"]}:{}};
  const result=await client.callTool({name,arguments:args},undefined,{timeout:150000});
  const evidence=JSON.stringify(result);
  const expected=["repo","stage",operation,stage,"--json",...extra];
  assert.equal(result.isError??false,code!==0,evidence);
  assert.deepEqual(result.structuredContent.command,expected,evidence);
  assert.equal(result.structuredContent.exitCode,code,evidence);
  if(text){
   assert.match(result.structuredContent.stderr,text,evidence);
   assert.ok(result.structuredContent.stderr.includes(stage),evidence);
  }else{
   const data=result.structuredContent.data;
   assert.equal(data.stage,stage,evidence);
   assert.equal(data.command,"lock",evidence);
   assert.equal(data.status,"passed",evidence);
  }
  assert.equal(readFileSync(join(empty,"stage.json"),"utf8"),stageDocument);
  assert.equal(existsSync(absent),false);
  console.log(JSON.stringify({name,exitCode:result.structuredContent.exitCode,argv:result.structuredContent.command}));
 }
 if(process.env.SEMIO_PROOF_MCP_GLOBAL_OPTIONS==="1"){
  await client.close();
  for(const args of [["--repo",root,"--lang=en","mcp"],["--lang","de","--repo="+root,"mcp"],["--json","mcp"]]){
   const sdk=new Client({name:"stage-global-options-proof",version:"1.0.0"});
   const connection=new StdioClientTransport({command:candidate,args,cwd:root,env,stderr:"pipe"});
   try{
    await sdk.connect(connection);
    assert.deepEqual((await listAll(sdk)).map(({name})=>name),tools.map(({name})=>name),JSON.stringify(args));
    const result=await sdk.callTool({name:"stage_lock",arguments:{stage:absent}},undefined,{timeout:150000});
    const evidence=JSON.stringify(result);
    assert.equal(result.structuredContent.exitCode,2,evidence);
    assert.deepEqual(result.structuredContent.command,["repo","stage","lock",absent,"--json"],evidence);
    assert.match(result.structuredContent.stderr,args[0]==="--lang"?/Kein vorbereiteter Änderungssatz/u:/No staged changeset/u,evidence);
    console.log(JSON.stringify({globalOptions:args,registered:tools.length,exitCode:result.structuredContent.exitCode}));
   }finally{await sdk.close();}
  }
 }
 assert.equal(await digest(candidate),sha256);
 console.log(JSON.stringify({sha256,policy:"ajv",registered:tools.length,wireCases:neutral.vectors.filter(row=>receiverSamples.some(({tool})=>tool===row.tool)).length}));
}catch(error){if(notes)console.error(notes.slice(-12000));throw error;}
finally{await client.close();rmSync(place,{force:true,recursive:true});}
