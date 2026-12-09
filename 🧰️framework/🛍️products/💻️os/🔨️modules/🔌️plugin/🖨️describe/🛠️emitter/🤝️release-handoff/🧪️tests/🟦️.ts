import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {join,basename} from "node:path";
import {mkdtemp,mkdir,writeFile,rm,access} from "node:fs/promises";
import {tmpdir} from "node:os";
import {spawn} from "node:child_process";
import {once} from "node:events";
import {fileURLToPath} from "node:url";
import {loadProductFunctionsSyncV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {collectDescriptorEmitterReleaseHandoffsV1,descriptorEmitterReleaseArtifactRequestV1,descriptorEmitterReleaseLeaseV1,readDescriptorEmitterReleaseReplyV1,descriptorEmitterReleaseJobAcceptsV1,type DescriptorEmitterReleaseRequestV1} from "../🟦️.ts";

test("the sealed release reply belongs to the same Original attempt and host",()=>{
 const valid=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/Reply"});
 for(const row of fixture.replyCases){
  const reply={request:{...fixture.request,...row.requestDelta},evidence:{...fixture.evidence,...row.evidenceDelta}};
  expect(valid(reply),row.id).toBe(row.validShape);
  const read=()=>readDescriptorEmitterReleaseReplyV1(reply,fixture.request as DescriptorEmitterReleaseRequestV1);
  if(row.accepted)expect(read(),row.id).toEqual(expect.objectContaining(fixture.evidence));
  else expect(read,row.id).toThrow();
 }
});

test("only ordinary success and structured source restart admit a sealed release producer reply",()=>{
 for(const row of fixture.terminalCases)expect(descriptorEmitterReleaseJobAcceptsV1(row.exit,75,row.sealed)).toBe(row.accept);
});

test("bounded collection retires only owned unheld attempts",async()=>{
 const validator=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/CollectionCase"}),replyValidator=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/Reply"}),db=new Database(":memory:"),held=new Set<string>(),released:string[]=[],retired:string[]=[],base="/products/eh",control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};
 try{
  db.exec("create table candidates(id text, kind text)");for(const row of fixture.collectionCases){expect(validator(row)).toBe(true);db.query("insert into candidates values(?,?)").run(row.id,row.kind);if(row.kind==="held")held.add(row.id);}
  const rows=new Map(fixture.collectionCases.map(row=>[row.id,row]));
  const collect=loadProductFunctionsSyncV1(new URL("../🟦️.ts",import.meta.url),["collectDescriptorEmitterReleaseHandoffsV1"],{join,checkResourceLeaseControl:()=>null,descriptorEmitterReleaseHandoffPolicyV1:schema.definitions.Protocol.const,opendir:async()=>({async *[Symbol.asyncIterator](){for(const row of fixture.collectionCases)yield{name:row.id,isDirectory:()=>true};yield{name:"foreign",isDirectory:()=>true};}}),lstat:async()=>({isDirectory:()=>true,isFile:()=>true,isSymbolicLink:()=>false,size:400}),descriptorEmitterReleaseLeaseV1:(_root:string,id:string)=>"handoff:"+id,acquireResourceLease:async({resource}:{resource:string})=>{const id=resource.slice(8);if(held.has(id))throw Error(`Resource lease timed out: ${resource}`);return{release:()=>released.push(id)};},readArtifactBytesV1:async(path:string)=>{const id=basename(path.slice(0,-"/handoff.json".length)),row=rows.get(id)!;return Buffer.from(JSON.stringify({request:{...fixture.request,id:row.kind==="mismatch"?fixture.request.id:id},evidence:fixture.evidence}));},validateJsonSchemaSubset:(_schema:unknown,value:unknown)=>replyValidator(value)?[]:["invalid"],schema,readArtifactPublicationManifestV1:async(path:string)=>({owner:rows.get(basename(path))!.kind==="foreign"?"foreign":"owner:"+basename(path),files:["handoff.json"]}),descriptorEmitterReleaseArtifactRequestV1:(_root:string,request:{id:string})=>({owner:"owner:"+request.id}),retireArtifactDirectoriesV1:async(paths:string[])=>{retired.push(...paths);return{retired:paths,held:[]};}}).collectDescriptorEmitterReleaseHandoffsV1;
  const answer=await collect("/products","/leases",control) as string[],oracle=db.query("select id from candidates where kind='owned' order by id").all() as {id:string}[];
  expect(answer).toEqual(oracle.map(row=>join(base,row.id)));expect(retired).toEqual(answer);expect(released.sort()).toEqual(fixture.collectionCases.filter(row=>row.kind!=="held").map(row=>row.id).sort());
 }finally{db.close();}
});

test("another process holds the nonce across a reader gap until it releases",async()=>{
 const root=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-handoff-")),products=join(root,"products"),leases=join(root,"leases"),request={...fixture.request,platform:process.platform} as DescriptorEmitterReleaseRequestV1,artifact=descriptorEmitterReleaseArtifactRequestV1(products,request),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};
 let child:ReturnType<typeof spawn>|undefined;
 try{
  await mkdir(artifact.path,{recursive:true});await mkdir(leases,{recursive:true});await writeFile(join(artifact.path,"handoff.json"),JSON.stringify({request,evidence:{...fixture.evidence,platform:process.platform}}));await writeFile(join(artifact.path,".semio-artifact.json"),JSON.stringify({version:1,owner:artifact.owner,files:["handoff.json"]}));
  child=spawn(process.execPath,[fileURLToPath(new URL("./hold.ts",import.meta.url)),leases,descriptorEmitterReleaseLeaseV1(products,request.id)],{stdio:["pipe","pipe","inherit"]});await once(child.stdout!,"data");
  expect(await collectDescriptorEmitterReleaseHandoffsV1(products,leases,control)).toEqual([]);await access(artifact.path);
  child.stdin!.write("release\n");await once(child,"exit");child=undefined;
  expect(await collectDescriptorEmitterReleaseHandoffsV1(products,leases,control)).toEqual([artifact.path]);await expect(access(artifact.path)).rejects.toThrow();
 }finally{child?.kill();await rm(root,{recursive:true,force:true});}
},30000);

test("a dead nonce holder leaves an owned orphan collectible",async()=>{
 const root=await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-orphan-")),products=join(root,"products"),leases=join(root,"leases"),request={...fixture.request,platform:process.platform} as DescriptorEmitterReleaseRequestV1,artifact=descriptorEmitterReleaseArtifactRequestV1(products,request),control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}};
 let child:ReturnType<typeof spawn>|undefined;
 try{
  await mkdir(artifact.path,{recursive:true});await mkdir(leases,{recursive:true});await writeFile(join(artifact.path,"handoff.json"),JSON.stringify({request,evidence:{...fixture.evidence,platform:process.platform}}));await writeFile(join(artifact.path,".semio-artifact.json"),JSON.stringify({version:1,owner:artifact.owner,files:["handoff.json"]}));
  child=spawn(process.execPath,[fileURLToPath(new URL("./hold.ts",import.meta.url)),leases,descriptorEmitterReleaseLeaseV1(products,request.id)],{stdio:["pipe","pipe","inherit"]});await once(child.stdout!,"data");const exited=once(child,"exit");child.kill();await exited;child=undefined;
  expect(await collectDescriptorEmitterReleaseHandoffsV1(products,leases,control)).toEqual([artifact.path]);await expect(access(artifact.path)).rejects.toThrow();
 }finally{child?.kill();await rm(root,{recursive:true,force:true});}
},30000);
