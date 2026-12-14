import {expect,test} from "bun:test";
import Ajv from "ajv";
import {blake3} from "@noble/hashes/blake3.js";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import authored from "../../🧩️factory-roster/🧪️tests/🔣️.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};
import fixture from "./🧪️physical.json" with {type:"json"};
import {observeTrustedReleaseGroupTransportV1} from "../🟦️.ts";

const sha256=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const text=(value:string)=>new TextEncoder().encode(value);

test("group transport projects only independently observed package bytes",async()=>{
 const oracle=new Ajv({strict:true}).compile(schema);
 for(const scenario of fixture.cases){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_SCRATCH??tmpdir(),"g-")),group=structuredClone(authored.group);
  const draw=(path:string,bytes:Uint8Array)=>{
   const target=join(root,path);mkdirSync(dirname(target),{recursive:true});writeFileSync(target,bytes);
   return {path,byteLength:bytes.byteLength,sha256:sha256(bytes)};
  };
  try{
   const descriptor=draw("packages/example/descriptor.semio",text(fixture.descriptor));
   group.descriptorSha256=descriptor.sha256;
   for(const member of group.members){
    const component=text(fixture.component+member.component);
    member.componentFile={...draw(member.componentFile.path,component),blake3:Buffer.from(blake3(component)).toString("hex")};
    member.descriptorFile=draw(member.descriptorFile.path,text(fixture.memberDescriptor+member.component));
    member.actor={...member.actor,...draw(member.actor.path,text(fixture.actor+member.component)),sourceComponentSha256:member.componentFile.sha256,sourceDescriptorByteSha256:member.descriptorFile.sha256};
    member.receipt={...member.receipt,wasmSha256:member.componentFile.sha256,wasmBytes:member.componentFile.byteLength,semanticDescriptorSha256:member.descriptorFile.sha256};
    member.compiler.originalArtifact={...member.compiler.originalArtifact,path:join(root,"original.wasm"),sha256:member.componentFile.sha256,byteLength:member.componentFile.byteLength};
   }
   const first=group.members[0]!;
   if(scenario.name==="merged-path-collision")descriptor.path=first.descriptorFile.path.toUpperCase();
   if(scenario.name==="merged-path-escape")descriptor.path="../descriptor.semio";
   if(scenario.name==="wasm")writeFileSync(join(root,first.componentFile.path),"changed");
   if(scenario.name==="descriptor")writeFileSync(join(root,first.descriptorFile.path),"changed");
   if(scenario.name==="actor")writeFileSync(join(root,first.actor.path),"changed");
   if(scenario.name==="merged-descriptor")writeFileSync(join(root,descriptor.path),"changed");
   if(scenario.name==="component-blake3")first.componentFile.blake3="0".repeat(64);
   if(scenario.name==="symlinked-parent"){
    const parent=dirname(join(root,first.componentFile.path));renameSync(parent,join(root,"linked"));
    symlinkSync(join(root,"linked"),parent,process.platform==="win32"?"junction":"dir");
   }
   const {version,...fields}=group,expected={...fields,apps:group.members.flatMap(row=>row.apps)};
   const result=observeTrustedReleaseGroupTransportV1(root,descriptor,group,expected as never,{
    maxBytes:1024,maxWork:500,chunkBytes:4,cancelled:()=>scenario.name==="cancelled",remainingMs:()=>1e4,onProgress:()=>{},
   });
   if(!scenario.accepted){await expect(result,scenario.name).rejects.toThrow();continue;}
   const projected=await result;
   expect(oracle(projected)).toBe(true);
   expect(projected.descriptor).toEqual(descriptor);
   expect(projected.factories.map(row=>row.componentFile)).toEqual(group.members.map(row=>row.componentFile));
   expect(projected.factories.map(row=>row.browserActor)).toEqual(group.members.map(row=>row.actor));
   expect(projected.factories.every(row=>!("compiler" in row)&&!("actorProducerSha256" in row))).toBe(true);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
