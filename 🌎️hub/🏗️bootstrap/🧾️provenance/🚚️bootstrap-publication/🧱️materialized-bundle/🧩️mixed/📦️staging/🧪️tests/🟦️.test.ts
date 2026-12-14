import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {closeSync,existsSync,fsyncSync,lstatSync,mkdirSync,mkdtempSync,openSync,readdirSync,readFileSync,realpathSync,rmSync,writeSync,writeFileSync} from "node:fs";
import {dirname,join,resolve,sep} from "node:path";
import Ajv from "ajv";
import ts from "typescript";
import catalog from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json" with {type:"json"};
import indexSchema from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️release-witness/🗃️index/🔣️.json" with {type:"json"};
import fixture from "../../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🧪️tests/🔣️.json" with {type:"json"};
import {canonicalPhaseJsonV1} from "../../../../../♻️phase-receipts/🟦️.ts";
import {assembleTrustedMixedBundleV1} from "../../🟦️.ts";

const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");

test("private mixed staging verifies carried files and binds its release witness before lending the generation",async()=>{
 const scratch=process.env.SEMIO_TEST_SCRATCH;
 if(!scratch)throw Error("SEMIO_TEST_SCRATCH required inside the active ticket");
 const root=mkdtempSync(resolve(scratch)+sep),input=join(root,"old"),dataRoot=join(root,"hub");
 const singleton=structuredClone(fixture.bundle.packages.find(row=>!row.group)!),group=fixture.bundle.packages.find(row=>row.group)!;
 singleton.pluginId="stdio";
 singleton.packageId="semio:stdio";
 for(const path of [input,dataRoot,join(input,"packages","stdio"),join(input,"plugin-modules")])mkdirSync(path,{recursive:true});
 writeFileSync(join(input,"packages","stdio","component.wasm"),"component");
 writeFileSync(join(input,"plugin-modules","fixture"),"browser");
 const bundlePath=join(input,"trusted-catalog.json"),bundle=Buffer.from(JSON.stringify({packages:[singleton]}));
 const receipt={bundlePath,bundleSha256:sha(bundle)};
 writeFileSync(bundlePath,bundle);
 const source={root:input,digest:group.group!.sourceCutDigest},selection=[singleton,group].map(row=>({pluginId:row.pluginId,componentPackageId:row.packageId}));
 const held:string[]=[];
 let corrupt=false,calls=0;
 const actualFile=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ast=ts.createSourceFile("staging.ts",actualFile,ts.ScriptTarget.Latest,true);
 const code=ts.transpileModule(ast.statements.filter(node=>!ts.isImportDeclaration(node)).map(node=>node.getText().replace(/^export /u,"")).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
 const ports={
  createHash,closeSync,fsyncSync,lstatSync,mkdirSync,mkdtempSync,openSync,readdirSync,realpathSync,rmSync,writeSync,dirname,join,assembleTrustedMixedBundleV1,canonicalPhaseJsonV1,
  trustedBootstrapProfileIdV1:()=>fixture.bundle.profiles[0]!.id,
  trustedBootstrapCommittedClaimsV1:()=>selection.map((spec,i)=>({spec,claims:{identity:{pluginId:spec.pluginId,packageId:spec.componentPackageId,version:[singleton,group][i]!.version}}})),
  trustedBootstrapResolveClosure:()=>new Map(selection.map(row=>[row.pluginId,[]])),
  withRetainedLocalHubSourceV1:async(_:unknown,__:unknown,fn:Function)=>fn(source),
  withLocalHubHostTaskV1:async(_:unknown,__:unknown,fn:Function)=>fn({dataRoot}),
  withRetainedMaterializedTrustedCatalogProductionV1:async(_:unknown,__:unknown,selected:unknown,fn:Function)=>{
   expect(selected).toEqual([selection[0]]);held.push("singleton");
   try{return await fn(receipt,{signal:new AbortController().signal},source.root);}finally{held.pop();}
  },
  withMaterializedTrustedFactoryGroupPackageV1:async(_:unknown,__:unknown,selection:unknown,stage:unknown,fn:Function)=>{
   calls++;held.push("factory");
   try{return await fn(group,{transport:group.group});}finally{held.pop();}
  },
  trustedBootstrapReadRegular:(path:string)=>readFileSync(path),
  trustedBootstrapGenerationReceipt:(row:unknown)=>row,
  trustedBootstrapVerifyGeneration:()=>{},
  createTrustedCatalogProvenanceDirectoryV1:(_:unknown,path:string)=>mkdirSync(path,{recursive:true}),
  checkResourceLeaseControl:()=>1e4,
  DOCUMENT_EXECUTION_TARGET_COMPONENT_MAX_BYTES:1073741824,trustedBootstrapFileObservationControlV1:()=>({}),
  trustedBootstrapFsyncDirectory:()=>{},
  trustedBootstrapWriteNew:(path:string,data:Uint8Array)=>writeFileSync(path,data,{flag:"wx"}),
  trustedCatalogByteClaimV1:async(root:string,path:string,_:unknown,chunk?:Function)=>{
   const bytes=readFileSync(path);
   chunk?.(corrupt?Buffer.from("altered"):bytes);
   return {relativePath:path.slice(root.length+1),sha256:sha(bytes),byteLength:bytes.length};
  },
 };
 const run=new Function(...Object.keys(ports),code+";return withRetainedMixedCatalogCandidateV1;")(...Object.values(ports));
 const ajv=new Ajv({strict:true}),defs=structuredClone(catalog);delete (defs as Partial<typeof defs>).$ref;ajv.addSchema(defs);const validate=ajv.compile(indexSchema);
 let privateRoot:string|undefined;
 try{
  await expect(run({}, {},selection,[group.pluginId],async(candidate:{root:string;generationId:string;bundlePath:string;bundleSha256:string})=>{
   privateRoot=candidate.root;
   expect(held).toEqual(["singleton","factory"]);
   expect(readFileSync(join(candidate.root,"packages","stdio","component.wasm"),"utf8")).toBe("component");
   expect(readFileSync(join(candidate.root,"plugin-modules","fixture"),"utf8")).toBe("browser");
   expect(sha(readFileSync(candidate.bundlePath))).toBe(candidate.bundleSha256);
   const index=JSON.parse(readFileSync(join(candidate.root,"trusted-release-witness-index.json"),"utf8"));
   expect(validate(index)).toBe(true);
   expect(index).toEqual({version:1,generationId:candidate.generationId,sourceCutDigest:source.digest,groups:[{pluginId:group.pluginId,packageId:group.packageId,releaseWitness:group.releaseWitness}]});
   throw Error("consumer failed");
  })).rejects.toThrow("consumer failed");
  expect(privateRoot).toBeDefined();
  expect(existsSync(privateRoot!)).toBe(false);
  expect(held).toEqual([]);
  corrupt=true;
  await expect(run({}, {},selection,[group.pluginId],async()=>{throw Error("unexpected consumer");})).rejects.toThrow("lost its measured source");
  expect(calls).toBe(1);
  expect(readdirSync(join(dataRoot,"trusted-catalog"))).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
