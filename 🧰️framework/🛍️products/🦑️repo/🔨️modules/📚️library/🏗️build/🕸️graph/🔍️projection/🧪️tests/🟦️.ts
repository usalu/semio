import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../📡️worker/🔣️.json" with {type:"json"};
import assemblySchema from "../🧩️assembly/🔣️.json" with {type:"json"};
import portableSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import generationSchema from "../../🕰️generations/🧬️schema/🔣️.json" with {type:"json"};
import {nativeBuildGraphAssemblyV1,nativeBuildProjectDocumentV1,nativeCatalogueNamesV1,nativeSealedBuildCatalogueV1,streamNativeBuildGraphV1} from "../📡️worker/🟦️.ts";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope,withScriptInvocationSignalV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("the native catalogue vectors match Ajv and ECMAScript UTF-16 ordering",()=>{
 const accepts=new Ajv({strict:false}).compile(schema);
 const {rows,names}=fixture.catalogue;
 expect(accepts({version:1,operation:"catalogue",subject:"targets",rows})).toBe(true);
 expect(accepts({version:1,operation:"catalogue",subject:"targets",rows:[[false]]})).toBe(false);
 expect([...new Set(rows.flat())].sort()).toEqual(names);
});

const executable=process.env.SEMIO_TEST_GRAPH_WORKER;
test.skipIf(!executable)("the original issued phase runs the native catalogue worker",async()=>{
 const {rows,names}=fixture.catalogue;
 const policy=schema.definitions.SealedCatalogue.const;
 const previous={SEMIO_TOOL_REPO:process.env.SEMIO_TOOL_REPO,SEMIO_ADMITTED_GRAPH_WORKER:process.env.SEMIO_ADMITTED_GRAPH_WORKER,[policy.environment]:process.env[policy.environment],[policy.presentationEnvironment]:process.env[policy.presentationEnvironment]};
 try{
  Object.assign(process.env,{SEMIO_TOOL_REPO:executable,SEMIO_ADMITTED_GRAPH_WORKER:"1",[policy.environment]:"1",[policy.presentationEnvironment]:"1"});
  const envelope=createScriptProcessEnvelope({version:1,owner:"test:admitted-graph-catalogue",maximumElapsedMilliseconds:10000},{},Date.now());
  await withScriptProcessEnvelope(envelope,async original=>{
   const phase=createIssuedResourceControlV1(original,"test:current-catalogue",5000);
   const projects=rows.map((targets,i)=>({name:"project-"+i,targets}));
   expect(await nativeCatalogueNamesV1(process.cwd(),"targets",projects,original,phase)).toEqual(names);
   expect(await nativeCatalogueNamesV1(process.cwd(),"projects",projects,original,phase)).toEqual(projects.map(row=>row.name));
   const unicodeProjects=rows.flat().map(name=>({name,targets:[]}));
   expect(await nativeCatalogueNamesV1(process.cwd(),"projects",unicodeProjects,original,phase)).toEqual(names);
   const {document,pretty}=fixture.renderProject,expected=JSON.parse(document);
   expect(JSON.stringify(expected,null,2)).toBe(pretty);
   expect(await nativeBuildProjectDocumentV1(process.cwd(),expected,original,phase)).toBe(pretty);
   const {token,repeat}=fixture.quotedRun;
   const longProject={...expected,name:token.repeat(repeat)};
   expect(await nativeBuildProjectDocumentV1(process.cwd(),longProject,original,phase)).toBe(JSON.stringify(longProject,null,2));
   const oversizedProject={...expected,payload:"ä".repeat(schema.definitions.Worker.const.maximumBytes/2)};
   expect(await nativeBuildProjectDocumentV1(process.cwd(),oversizedProject,original,phase)).toBeUndefined();
   const hash=createHash("sha256"),prettyProject=JSON.stringify(oversizedProject,null,2)+"\n";
   expect(await streamNativeBuildGraphV1(process.cwd(),oversizedProject,original,phase,{write(chunk,complete){hash.update(chunk);complete();}})).toBe(true);
   expect(hash.digest("hex")).toBe(createHash("sha256").update(prettyProject).digest("hex"));
   const sealedDocument=JSON.stringify(fixture.sealed.document),{identity,generation}=fixture.sealed.document;
   const seal={document:sealedDocument,identity,generation,sha256:createHash("sha256").update(sealedDocument).digest("hex")};
   expect(await nativeSealedBuildCatalogueV1(process.cwd(),"targets",seal,original,phase,"text")).toEqual({document:fixture.sealed.expected.documents.targets.text,unavailable:fixture.sealed.expected.unavailable});
   expect(await nativeSealedBuildCatalogueV1(process.cwd(),"projects",seal,original,phase)).toEqual({names:fixture.sealed.expected.projects,unavailable:fixture.sealed.expected.unavailable});
  });
  const controller=new AbortController();
  await expect(withScriptProcessEnvelope(envelope,async original=>withScriptInvocationSignalV1(original,controller.signal,async child=>{
   const reader=createIssuedResourceControlV1(child,"test:cancel-catalogue",5000);
   controller.abort(Error("stop admitted catalogue"));
   return nativeCatalogueNamesV1(process.cwd(),"projects",rows.flat().map(name=>({name,targets:[]})),child,reader);
  }))).rejects.toThrow("stop admitted catalogue");
 }finally{
  for(const [key,value] of Object.entries(previous))if(value===undefined)delete process.env[key];else process.env[key]=value;
 }
});


test.skipIf(!executable)("whole graph native streaming exceeds capture limits and preserves byte order and cancellation",async()=>{
 const graph={...fixture.graph,namedInputs:{bulk:Array<string>(18000).fill('escaped "\\ 𐐀 '+ "x".repeat(1024))}} as unknown as Parameters<typeof streamNativeBuildGraphV1>[1];
 const expected=JSON.stringify(graph,null,2)+"\n",oracle=createHash("sha256").update(expected).digest("hex");
 const previous={SEMIO_TOOL_REPO:process.env.SEMIO_TOOL_REPO,SEMIO_ADMITTED_GRAPH_WORKER:process.env.SEMIO_ADMITTED_GRAPH_WORKER};
 try{
  Object.assign(process.env,{SEMIO_TOOL_REPO:executable,SEMIO_ADMITTED_GRAPH_WORKER:"1"});
  const envelope=()=>createScriptProcessEnvelope({version:1,owner:"test:admitted-graph-stream",maximumElapsedMilliseconds:20000},{},Date.now());
  await withScriptProcessEnvelope(envelope(),async original=>{
   const phase=createIssuedResourceControlV1(original,"test:current-graph-stream",19000),hash=createHash("sha256");
   let bytes=0;
   expect(await streamNativeBuildGraphV1(process.cwd(),graph,original,phase,{write(chunk,complete){
    hash.update(chunk);bytes+=Buffer.byteLength(chunk);complete();
   }})).toBe(true);
   expect(bytes).toBe(Buffer.byteLength(expected));
   expect(hash.digest("hex")).toBe(oracle);
  });
  const controller=new AbortController();
  let bytes=0;
  await expect(withScriptProcessEnvelope(envelope(),async parent=>withScriptInvocationSignalV1(parent,controller.signal,async original=>{
   const phase=createIssuedResourceControlV1(original,"test:cancel-graph-stream",19000);
   await streamNativeBuildGraphV1(process.cwd(),graph,original,phase,{write(chunk,complete){
    bytes+=Buffer.byteLength(chunk);complete();controller.abort(Error("stop the original graph rendering"));
   }});
  }))).rejects.toThrow("stop the original graph rendering");
  expect(bytes).toBeGreaterThan(0);
  expect(bytes).toBeLessThan(Buffer.byteLength(expected));
 }finally{
  for(const [key,value] of Object.entries(previous))if(value===undefined)delete process.env[key];else process.env[key]=value;
 }
},25000);

test.skipIf(!executable)("the authenticated sealed catalogue agrees with independent schema, hashing and projection oracles",()=>{
 const {document,expected}=fixture.sealed;
 const worker=schema.definitions.Worker.const;
 const valid=new Ajv({strict:false}).compile({...generationSchema,$ref:"#/definitions/Manifest"});
 const policy=schema.definitions.SealedCatalogue.const;
 const validHeader=new Ajv({strict:false}).compile(schema.definitions.SealedCatalogueHeader);
 const validResult=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/SealedCatalogueResult"});
 const invoke=(data:unknown)=>{
  const document=JSON.stringify(data,null,2),sha256=createHash("sha256").update(document).digest("hex");
  return (overrides:Record<string,unknown>)=>{
   const header={version:1,subject:"targets",sha256,identity:fixture.sealed.document.identity,generation:9,...overrides};
   return Bun.spawnSync([executable!,policy.argument],{stdin:Buffer.from(JSON.stringify(header)+"\n"+document)});
  };
 };
 const header={version:1,subject:"targets",sha256:"a".repeat(64),identity:document.identity,generation:9};
 expect(validHeader(header)).toBe(true);
 for(const mutation of [{subject:"unknown"},{presentation:"xml"},{version:2},{extra:true},{generation:-1}]){
  expect(validHeader({...header,...mutation})).toBe(false);
  expect(invoke(document)(mutation).exitCode).toBe(2);
 }
 expect(valid(document),JSON.stringify(valid.errors)).toBe(true);
 const projects=Object.entries(document.owners).filter(([,row])=>row.kind==="project");
 expect(projects.map(([name])=>name).sort()).toEqual(expected.projects);
 expect([...new Set(projects.flatMap(([,row])=>row.targets))].sort()).toEqual(expected.targets);
 for(const subject of ["projects","targets"] as const){
  const run=invoke(document)({subject});
  expect(run.exitCode,run.stderr.toString()).toBe(0);
  const result=JSON.parse(run.stdout.toString());
  expect(result).toEqual({version:1,catalogue:{names:expected[subject],unavailable:expected.unavailable}});
  expect(validResult(result.catalogue)).toBe(true);
  expect(validResult({...result.catalogue,document:""})).toBe(false);
  for(const presentation of ["text","json"] as const){
   expect(validHeader({...header,subject,presentation})).toBe(true);
   const rendered=invoke(document)({subject,presentation});
   const independent=presentation==="text"?expected[subject].join("\n"):JSON.stringify(expected[subject],null,2);
   expect(independent).toBe(expected.documents[subject][presentation]);
   expect(rendered.exitCode,rendered.stderr.toString()).toBe(0);
   const result=JSON.parse(rendered.stdout.toString());
   expect(result).toEqual({version:1,catalogue:{document:independent,unavailable:expected.unavailable}});
   expect(validResult(result.catalogue)).toBe(true);
  }
 }
 for(const mutation of [{sha256:"c".repeat(64)},{generation:8},{identity:"c".repeat(64)}]){
  const run=invoke(document)(mutation);
  expect(run.exitCode).toBe(2);
  expect(run.stdout.length).toBe(0);
 }
 const malformed={...document,catalogueUnavailable:[{...document.catalogueUnavailable[0],unexpected:true}]};
 expect(valid(malformed)).toBe(false);
 expect(invoke(malformed)({}).exitCode).toBe(2);
 const {catalogueUnavailable:_,...older}=document;
 expect(valid(older)).toBe(true);
 expect(invoke(older)({}).exitCode).toBe(worker.unavailable);
});

test.skipIf(!executable)("whole graph assembly reconstructs the portable schema and rejects a substituted member or dangling edge before output",()=>{
 const assembly=fixture.assembly,manifest=fixture.sealed.document,document=JSON.stringify(manifest),policy=assemblySchema.definitions.Policy.const;
 const begin={kind:"begin",identity:manifest.identity,generation:manifest.generation,sha256:createHash("sha256").update(document).digest("hex"),registry:assembly.expected.admission.registry,document};
 const ajv=new Ajv({strict:false}),validFrame=ajv.compile(assemblySchema),validOutput=ajv.compile(portableSchema);
 const rows=[begin,...assembly.members,assembly.tail];
 expect(rows.every(row=>validFrame(row))).toBe(true);
 expect(validOutput(assembly.expected),JSON.stringify(validOutput.errors)).toBe(true);
 const run=(frames:readonly unknown[])=>Bun.spawnSync([executable!,policy.argument],{stdin:Buffer.from(frames.map(row=>JSON.stringify(row)+"\n").join("")),timeout:10000});
 const result=run(rows);
 expect(result.exitCode,result.stderr.toString()).toBe(0);
 expect(result.stdout.toString()).toBe(policy.ready+"\n"+JSON.stringify(assembly.expected,null,2)+"\n");
 for(const {index,fields} of assembly.positionalFrames){
  const frames:unknown[]=rows.slice(),row=rows[index] as Record<string,unknown>;
  frames[index]=fields.map(field=>row[field]);
  expect(validFrame(frames[index])).toBe(false);
  expect(run(frames).exitCode).toBe(2);
 }
 const repeated=structuredClone(manifest);
 const owner=repeated.owners[assembly.duplicateTargetOwner as keyof typeof repeated.owners];
 owner.targets.fill(owner.targets[0]!);
 const altered=JSON.stringify(repeated);
 expect(run([{...begin,document:altered,sha256:createHash("sha256").update(altered).digest("hex")},...rows.slice(1)]).exitCode).toBe(2);
 for(const {index,key} of assembly.repeatedFrameFields){
  const frames=rows.map((row,i)=>i===index?JSON.stringify(row).replace("{","{"+JSON.stringify(key)+":null,"):JSON.stringify(row));
  const result=Bun.spawnSync([executable!,policy.argument],{stdin:Buffer.from(frames.join("\n")+"\n"),timeout:10000});
  expect(result.exitCode,key).toBe(2);
  expect(result.stdout.toString()).toBe(policy.ready+"\n");
 }
 const [first,second]=assembly.members,tail=assembly.tail;
 const compact=structuredClone(first!);
 Object.values(compact.project.targets)[0]!.inputs=[{env:"SEMIO_SOURCE_CLOSURE_"+"a".repeat(64)}] as any;
 for(const invalid of [
  [{...begin,sha256:"c".repeat(64)},first,second,tail],
  [begin,{...first,fragment:"c".repeat(64)},second,tail],
  [begin,{...first,project:{...first!.project,root:"pkg/substitute"}},second,tail],
  [begin,first,first,tail],
  [begin,first,tail],
  [begin,compact,second,tail],
  [begin,first,second,{...tail,dependencies:[{source:first!.name,target:"unbound"}]}],
  [begin,first,second,{...tail,unavailable:[]}],
  [...rows,tail],
 ]){
  const failed=run(invalid);
  expect(failed.exitCode,failed.stderr.toString()).toBe(2);
  expect(failed.stdout.toString()).toBe(policy.ready+"\n");
 }
});

test.skipIf(!executable)("a sealed named project reads only its admitted scope and writes its exact bytes after validation",()=>{
 const {assembly}=fixture,manifest=fixture.sealed.document,document=JSON.stringify(manifest),policy=assemblySchema.definitions.Policy.const;
 const validate=new Ajv({strict:false}).compile(assemblySchema);
 for(const {project,owners,members,valid} of assembly.projectScopes){
  const scope={project,owners};
  const begin={kind:"begin",identity:manifest.identity,generation:manifest.generation,sha256:createHash("sha256").update(document).digest("hex"),registry:assembly.expected.admission.registry,document,scope};
  const tail={...assembly.tail,dependencies:[],unavailable:[]};
  const rows=[begin,...members.map(index=>assembly.members[index]),tail];
  if(valid)expect(rows.every(row=>validate(row)),JSON.stringify(validate.errors)).toBe(true);
  const result=Bun.spawnSync([executable!,policy.projectArgument],{stdin:Buffer.from(rows.map(row=>JSON.stringify(row)+"\n").join("")),timeout:10000});
  expect(result.exitCode,result.stderr.toString()).toBe(valid?0:2);
  const record=assembly.members.find(row=>row.name===project)?.project;
  expect(result.stdout.toString()).toBe(policy.projectReady+"\n"+(valid?JSON.stringify(record,null,2)+"\n":""));
 }
});

test.skipIf(!executable)("native named selection from an admitted graph has exact keys and output bytes",()=>{
 const accepts=new Ajv({strict:false}).compile(schema);
 const projects=Object.fromEntries(fixture.assembly.members.map(({name,project})=>[name,project]));
 for(const selection of fixture.assembly.projectSelections){
  const {name,index}=selection;
  const request={version:1,operation:"select-project",name,projects};
  expect(accepts(request),JSON.stringify(accepts.errors)).toBe(true);
  const result=Bun.spawnSync([executable!,schema.definitions.Worker.const.argument],{stdin:Buffer.from(JSON.stringify(request)),timeout:10000});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  const expected=Object.hasOwn(projects,name)?JSON.stringify(projects[name],null,2):null;
  expect(expected).toBe(index===undefined?null:JSON.stringify(fixture.assembly.members[index]!.project,null,2));
  expect(JSON.parse(result.stdout.toString())).toEqual({version:1,document:expected});
 }
});

for(const scoped of [false,true])test.skipIf(!executable)(`cancelling the original aborts ${scoped?"scoped":"whole"} assembly without partial output`,async()=>{
 const previous={SEMIO_TOOL_REPO:process.env.SEMIO_TOOL_REPO,SEMIO_ADMITTED_GRAPH_WORKER:process.env.SEMIO_ADMITTED_GRAPH_WORKER};
 const controller=new AbortController(),manifest=fixture.sealed.document;
 const envelope=createScriptProcessEnvelope({version:1,owner:"test:cancel-native-assembly",maximumElapsedMilliseconds:10000},{},Date.now());
 let bytes=0,memberSent=false;
 try{
  Object.assign(process.env,{SEMIO_TOOL_REPO:executable,SEMIO_ADMITTED_GRAPH_WORKER:"1"});
  await expect(withScriptProcessEnvelope(envelope,async parent=>withScriptInvocationSignalV1(parent,controller.signal,async original=>{
   const phase=createIssuedResourceControlV1(original,"test:current-native-assembly",5000);
   const assembly=await nativeBuildGraphAssemblyV1(process.cwd(),original,{write(value,complete){bytes+=Buffer.byteLength(value);complete();}},async()=>{});
   expect(assembly).toBeDefined();
   const document=JSON.stringify(manifest),[member]=fixture.assembly.members;
   await assembly!({witness:{document,sha256:createHash("sha256").update(document).digest("hex"),identity:manifest.identity,generation:manifest.generation},
    owners:manifest.owners as any,registry:fixture.assembly.expected.admission.registry,namedInputs:fixture.assembly.tail.namedInputs,
    scope:scoped?{project:member!.name,owners:[member!.name]}:undefined,async read(consume){
     await consume({[member!.name]:member!.project});memberSent=true;
     controller.abort(Error("abort the retained member stream"));
     controller.signal.throwIfAborted();
     throw Error("unreachable");
    }},phase);
  }))).rejects.toThrow("abort the retained member stream");
  expect(memberSent).toBe(true);
  expect(bytes).toBe(0);
 }finally{
  for(const [key,value] of Object.entries(previous))if(value===undefined)delete process.env[key];else process.env[key]=value;
 }
});
