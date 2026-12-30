import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";
import {rootTestBuildArgumentsV1} from "../🟦️.ts";
const library=join(import.meta.dir,"../../../.."),validate=new Ajv({strict:false}).compile(schema.$defs.Case);
const declaration=(source:string,name:string)=>{const ast=ts.createSourceFile("source.ts",source,ts.ScriptTarget.Latest,true),node=ast.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);if(!node)throw Error("Actual root birth declaration required: "+name);return node.getText(ast);};

test("closed fresh and received birth vectors preserve Original and agree with SQLite selection",async()=>{
 const source=readFileSync(join(import.meta.dir,"../🟦️.ts"),"utf8"),helper=readFileSync(join(library,"🚨️policy/🧭️entrypoints/🟦️.ts"),"utf8"),declared=["daemon-output-observation"],db=new Database(":memory:");
 try{for(const row of cases){expect(validate(row),JSON.stringify(validate.errors)).toBe(true);const query=db.query("SELECT CASE WHEN ?1 THEN 'received' WHEN (json_array_length(?2)=3 AND json_extract(?2,'$[0]')='test' AND json_extract(?2,'$[1]')='cache' AND EXISTS(SELECT 1 FROM json_each(?3) WHERE value=json_extract(?2,'$[2]'))) OR (json_array_length(?2)>=2 AND json_extract(?2,'$[0]')='schema' AND json_extract(?2,'$[1]') IN ('verify','entries','compile') AND NOT EXISTS(SELECT 1 FROM json_each(?2) WHERE value IN ('-h','--help'))) OR (((json_array_length(?2)>=2 AND json_extract(?2,'$[0]') IN ('test','dev') AND json_extract(?2,'$[1]')='storybook') OR (json_extract(?2,'$[0]')='components' AND json_extract(?2,'$[1]') IN ('iterate','describe','profile-independence')) OR (json_array_length(?2)=5 AND json_extract(?2,'$[0]')='components' AND json_extract(?2,'$[1]')='export-model' AND json_extract(?4,'$.SEMIO_BUILD_MODE')='release' AND NOT EXISTS(SELECT 1 FROM json_each(?2) WHERE key>=2 AND (trim(value)='' OR value LIKE '-%'))) OR (json_extract(?2,'$[0]')='dev' AND json_extract(?2,'$[1]')='time-travel' AND json_extract(?4,'$.SEMIO_BUILD_MODE') IN ('prototype','release') AND (SELECT COUNT(*) FROM json_each(?2) WHERE value='--variant')=1 AND (SELECT COUNT(*) FROM json_each(?2) WHERE value='--renderer')=1 AND EXISTS(SELECT 1 FROM json_each(?2) a JOIN json_each(?2) b ON b.key=a.key+1 WHERE a.value='--variant' AND b.value IN (SELECT json_extract(value,'$.variant') FROM json_each(?5))) AND EXISTS(SELECT 1 FROM json_each(?2) a JOIN json_each(?2) b ON b.key=a.key+1 WHERE a.value='--renderer' AND b.value IN ('react','wgpu'))) OR (json_array_length(?2)=2 AND ((json_extract(?2,'$[0]')='build' AND json_extract(?2,'$[1]')='storybook') OR (json_extract(?2,'$[0]')='dev' AND json_extract(?2,'$[1]')='storybook-static')))) AND NOT EXISTS(SELECT 1 FROM json_each(?2) WHERE value IN ('-h','--help'))) THEN 'build' ELSE 'workspace' END expected").get(row.received?1:0,JSON.stringify(row.argv),JSON.stringify(declared),JSON.stringify(row.environment??{}),readFileSync(join(import.meta.dir,"🧫️catalog/🚀️playgrounds.json"),"utf8")) as {expected:string};expect(query.expected).toBe(row.expected);if(row.buildArguments){const activation=db.query("SELECT json_array('run','@semio-tech/framework-os-dev:activate-' || (SELECT b.value FROM json_each(?2) a JOIN json_each(?2) b ON b.key=a.key+1 WHERE a.value='--variant') || '-' || (SELECT b.value FROM json_each(?2) a JOIN json_each(?2) b ON b.key=a.key+1 WHERE a.value='--renderer') || '-' || json_extract(?1,'$.SEMIO_BUILD_MODE')) args").get(JSON.stringify(row.environment),JSON.stringify(row.argv)) as {args:string};expect(JSON.parse(activation.args)).toEqual(row.buildArguments);}
 const original={identity:Symbol("actual received Original")},environment={marker:"env",...row.environment,SEMIO_PLUGIN_CATALOG:join(import.meta.dir,"🧫️catalog")},calls:unknown[][]=[],captured:unknown[]=[];
 const factoryCode=ts.transpile(declaration(source,"rootTestFreshCapabilitiesV1").replace(/^export /u,""),{target:ts.ScriptTarget.ESNext}).replace('import("../../../⚡️caching/🗂️suites/🟦️.ts")',"Promise.resolve(ports.table)").replace('import("../../../🏗️build/📥️caller/📤️child/🟦️.ts")',"Promise.resolve(ports.build)").replace('import("../../../🏃️process/🔌️providers/🟦️.ts")',"Promise.resolve(ports.providers)");
 const fresh=new Function("rootTestBuildArgumentsV1","ports",factoryCode+";return rootTestFreshCapabilitiesV1;")(rootTestBuildArgumentsV1,{table:{readCachingTestTableV1:()=>({codeSuites:declared})},providers:{issueRepositoryScriptProvidersV1:(environment:unknown)=>calls.push(["providers",environment])},build:{createBuildBootstrapCapabilitiesV1:async(...args:unknown[])=>{calls.push(args);return{native:"issued-at-birth"};}}});
 const helperCode=ts.transpile(declaration(helper,"runWorkspaceScriptMain").replace(/^export /u,""),{target:ts.ScriptTarget.ESNext});
 const capacityEnvironment={SEMIO_CAPACITY_GRANT:"synthetic"},capacityPending=Promise.resolve(capacityEnvironment),serviceCapacity={identity:Symbol("service capacity")};
 const capacityInvocations:unknown[]=[];
 let capacityDepth=0;
 const withCapacity=async(invocation:unknown,environment:unknown,body:()=>Promise<void>,pending:unknown,service:unknown)=>{
  expect(environment).toBe(capacityEnvironment);
  expect(pending).toBe(capacityPending);
  expect(service).toBe(serviceCapacity);
  capacityInvocations.push(invocation);
  capacityDepth++;
  try{await body();}finally{capacityDepth--;}
 };
 const run=new Function("process","SCRIPT_PROCESS_INVOCATION_ENV","runScriptMain","receiveScriptProcessInvocation","readScriptPolicy","withScriptProcessEnvelope","createScriptProcessEnvelope","withScriptInvocationCapacityV1",helperCode+";return runWorkspaceScriptMain;")(
  {env:row.received?{wire:"original-wire"}:{}},"wire",
  async(_router:unknown,options:{invocation:unknown})=>{
   expect(capacityDepth).toBe(row.received?2:1);
   captured.push(options.invocation);
  },
  async(env:{wire:string},body:(original:unknown)=>Promise<void>)=>{expect(env.wire).toBe("original-wire");await body(original);},
  (policy:unknown)=>policy,async(envelope:unknown,body:(original:unknown)=>Promise<void>)=>body(envelope),(_policy:unknown,capabilities:unknown)=>({capabilities}),withCapacity,
 );
 await run({repoRoot:"/repo"},{freshCapabilities:()=>fresh("/repo",row.argv,environment),capacityEnvironment,capacityPending,serviceCapacity});
 expect(capacityDepth).toBe(0);
 expect(capacityInvocations).toHaveLength(row.received?2:1);
 for(const invocation of capacityInvocations)expect(invocation).toBe(captured[0]);
 if(row.received){expect(captured[0]).toBe(original);expect(calls).toEqual([]);}else if(row.expected==="build"){expect(calls).toEqual([["providers",environment],["/repo",row.buildArguments??row.argv,environment]]);expect(captured[0]).toEqual({capabilities:{native:"issued-at-birth"}});}else{expect(calls).toEqual([]);expect(captured[0]).toEqual({capabilities:{workspaceRoot:"/repo"}});}
 }}finally{db.close();}
});


test("direct release component export is an exact root request",()=>{
 const db=new Database(":memory:");
 try {
  for (const row of cases.filter(row=>row.argv[1]==="export-model"&&!row.received)) {
   expect(validate(row)).toBe(true);
   const oracle=db.query("SELECT json_array_length(?1)=5 AND json_extract(?1,'$[0]')='components' AND json_extract(?1,'$[1]')='export-model' AND json_extract(?2,'$.SEMIO_BUILD_MODE')='release' AND NOT EXISTS(SELECT 1 FROM json_each(?1) WHERE key>=2 AND (trim(value)='' OR value LIKE '-%')) allowed").get(JSON.stringify(row.argv),JSON.stringify(row.environment??{})) as {allowed:number|null};
   expect(Boolean(oracle.allowed)).toBe(row.expected==="build");
   expect(rootTestBuildArgumentsV1(row.argv,[],row.environment??{})).toEqual(oracle.allowed?row.argv:null);
  }
 } finally {db.close();}
});
