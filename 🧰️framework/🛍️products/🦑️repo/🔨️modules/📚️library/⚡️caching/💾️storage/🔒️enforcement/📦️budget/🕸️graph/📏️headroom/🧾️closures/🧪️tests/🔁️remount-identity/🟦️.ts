import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import ts from"typescript";
import{createHash}from"node:crypto";
import{readFileSync}from"node:fs";
import{join,dirname,relative,sep}from"node:path";
import{validateJsonSchemaSubset}from"@semio-tech/schema-validator-ts";
import{physicalSourceOriginV1}from"../../../../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import{classifyBuildGraphRetirementStateV1}from"../../🪟️policy/🟦️.ts";
import{role}from"../../🏷️names/🟦️.ts";
import{retirementIntentOfV1}from"../../../../../../../../../🏗️build/🏡️resident/🏛️service/🧯️failure/🟨️.mjs";
import component from"../../🧬️schema/🔣️.json";
import fixture from"./🧫️cases.json";
const hash=(value:Uint8Array|string)=>createHash("sha256").update(value).digest("hex");
const origin=physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL);
const tree=ts.createSourceFile("closures.ts",readFileSync(new URL("../../🟦️.ts",origin),"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
const declared=(node:ts.Statement,names:string[])=>(ts.isFunctionDeclaration(node)||ts.isClassDeclaration(node))&&Boolean(node.name&&names.includes(node.name.text))||ts.isVariableStatement(node)&&node.declarationList.declarations.some(row=>ts.isIdentifier(row.name)&&names.includes(row.name.text));
const declarations=(names:string[])=>tree.statements.filter(node=>declared(node,names)).map(node=>node.getText(tree).replace(/^export /u,"")).join("\n");
const execute=(code:string,ports:Record<string,unknown>,answer:string):any=>Function(...Object.keys(ports),ts.transpileModule(code,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText+";return "+answer)(...Object.values(ports));
const helpers=["durableStamp","durableDriftV1","directoryIdentity","RetirementIntentRefusalV1","parseRetirementIntentV1","safeRelative","groupCoordinate","retirementCatalog"];
const P=component.definitions.Protocol.const;
const run=(ports:Record<string,unknown>,answer:string)=>execute(declarations(helpers),{P,schema:component,validateJsonSchemaSubset,join,dirname,relative,sep,hash,role,classifyBuildGraphRetirementStateV1,descriptorDriftV1:()=>"moved",...ports},answer);
const independent=new Database(":memory:");

/** 🔁️ A persisted member stamp or directory identity compares equal across a remount that renumbers the device, checked against SQLite string arithmetic. */
test("persisted retirement identities drop the device number and survive a remount",()=>{
 const durable=run({},"durableStamp"),drift=run({},"durableDriftV1"),identity=run({},"directoryIdentity");
 for(const row of fixture.stamps){
   const oracle=independent.query("select case when ?1 = substr(?2, instr(?2, ':') + 1) then 'same' else 'other' end result").get(row.persisted,row.live)as{result:string};
   expect(drift(row.persisted,row.live),row.id).toBe(row.drift);
   if(row.drift==="same")expect(oracle.result,row.id).toBe("same");
  }
  for(const row of fixture.directories){
   const oracle=independent.query("select substr(r, 1, instr(r, ':') + instr(substr(r, instr(r, ':') + 1), ':') - 1) result from (select substr(?1, instr(?1, ':') + 1) r)").get(row.stamp)as{result:string};
   const proof={directories:new Map([["d",{stamp:row.stamp}]])};
   expect(identity(proof,"d"),row.id).toBe(row.identity);expect(durable(row.stamp).split(":").length).toBe(row.stamp.split(":").length-1);expect(oracle.result,row.id).toBe(row.identity);
  }
  expect(identity({directories:new Map()},"absent")).toBeUndefined();
});

/** 🧬️ The persisted plan schema admits only device-free identities and six-part member stamps, validated by Ajv and the repository validator alike. */
test("retirement plan schema refuses device-bearing identities and stamps",()=>{
 const valid=new Ajv({strict:true}).compile({definitions:component.definitions,$ref:"#/definitions/RetirementPlan"}),base={source:"inference/ip",identity:"340215:16877",directories:[{path:"",identity:"340215:16877"}],members:[{path:"a".repeat(24)+".json",kind:"precision",hash:"a".repeat(64),stamp:"340300:33188:1:10:111:222",bytes:10}],references:[],retention:"exact"};
 expect(valid(base)).toBe(true);expect(validateJsonSchemaSubset(component.definitions.RetirementPlan,base,component)).toEqual([]);
 for(const bad of[{...base,identity:"16777247:340215:16877"},{...base,directories:[{path:"",identity:"16777247:340215:16877"}]},{...base,members:[{...base.members[0],stamp:"16777247:340300:33188:1:10:111:222"}]}]){expect(valid(bad)).toBe(false);expect(validateJsonSchemaSubset(component.definitions.RetirementPlan,bad,component).length).toBeGreaterThan(0);}
});

/** 🧯️ The catalog proof of a committed retirement intent passes after a remount and refuses a stale or edited intent with the typed refusal that names the intent file. */
test("retirement catalog survives a simulated remount and refuses stale intents typed",()=>{
 const root=join(sep,"img"),catalog=join(root,"retired"),name="a".repeat(24)+".json",kind=role("inference/ip/"+name);
 for(const row of fixture.intents){
  const plan={source:"inference/ip",identity:row.identity,directories:[{path:"",identity:row.identity}],members:[{path:name,kind,hash:"b".repeat(64),stamp:row.member,bytes:10}],references:[],retention:"exact"},id=hash(JSON.stringify(plan)),intent=join(catalog,id+".json"),data=join(catalog,id+".d"),text=JSON.stringify({version:1,plan,committed:true});
  const proof:any={image:{root},rows:new Map<string,any>([[intent,{path:intent,bytes:text.length,stamp:"1:1:33188:1:1:1:1"}],[join(data,name),{path:join(data,name),bytes:10,stamp:row.live}]]),directories:new Map<string,any>([[data,{path:data,stamp:row.retired,names:[name]}]]),intents:new Map(),references:new Set(),retainAll:false};
  const attempt=()=>run({smallBytes:()=>Buffer.from(text),missingLeaf:()=>{},check:()=>{}},"retirementCatalog")(proof);
  if(row.refusal===null){expect(attempt,row.id).not.toThrow();expect(proof.intents.get(id)?.state,row.id).toBeDefined();}
  else{let failure:any;try{attempt();}catch(error){failure=error;}expect(failure?.code,row.id).toBe("GRAPH_RETIREMENT_INTENT_REFUSED");expect(failure.intent,row.id).toBe(intent);expect(failure.reason,row.id).toBe(row.refusal);expect(failure.message).toContain(intent);expect(retirementIntentOfV1(new Error("wrapped",{cause:failure})),row.id).toEqual({intent,reason:row.refusal});}
 }
});
