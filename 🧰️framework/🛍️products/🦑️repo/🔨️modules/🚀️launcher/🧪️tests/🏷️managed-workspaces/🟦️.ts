import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import {readFileSync} from "node:fs";

const module=new URL("../../",import.meta.url),repository=new URL("../../../../../",module),read=(path:string,base=module)=>JSON.parse(readFileSync(new URL(path,base),"utf8")),schema=read("📦️workspaces/🧬️schema/🔣️.json"),corpus=read("📦️workspaces/🧫️fixtures/🏷️managed.json"),source=read(schema.$defs.Protocol.const.managed.sourceSchema,repository),protocol=source.$defs.SourceNamespaceClassificationProtocol.const,consumer=read(schema.$defs.Protocol.const.managed.consumerSchema,repository).$defs.Protocol.const,neutral="/cache/"+consumer.directory+"/"+consumer.neutralRoot+"/node_modules";

test("managed namespace classification matches the existing ready schema without granting authority",()=>{
 const ajv=new Ajv({strict:true}),shape=ajv.compile(source.$defs.SourceOwnerReady),rowShape=ajv.compile(schema.$defs.ManagedCase),classification=ajv.compile(schema.$defs.NamespaceClassification),generation="a".repeat(64),sourceDirectory="/workspace/node_modules",targetDirectory="/cache/j/"+generation.slice(0,protocol.generationPrefixUnits)+"/node_modules";
 for(const row of corpus){expect(rowShape(row),row.id).toBe(true);const binding={sourceDirectory,targetDirectory},claim:any={version:source.$defs.SourceOwnerReady.properties.version.const,purpose:source.$defs.SourceOwnerReady.properties.purpose.const,scope:protocol.rootScope,generation,ownerRelationSha256:"b".repeat(64),groupSha256:"c".repeat(64),recipeSha256:"d".repeat(64),members:[],bindings:[binding],ownerReferences:[],singletons:[]};let target=targetDirectory;
  switch(row.mutation){case"neutral":case"neutral-wrong":case"neutral-linked":case"neutral-linked-wrong":case"neutral-target":case"neutral-duplicate":binding.sourceDirectory=row.mutation==="neutral-wrong"||row.mutation==="neutral-linked-wrong"?"/cache/foreign/neutral/node_modules":neutral;if(row.mutation==="neutral-target")binding.targetDirectory="/wrong";if(row.mutation==="neutral-duplicate")claim.bindings.push(binding);break;case"generation":claim.generation="e".repeat(64);break;case"binding-source":binding.sourceDirectory="/wrong";break;case"binding-target":binding.targetDirectory="/wrong";break;case"purpose":claim.purpose="forged";break;case"version":claim.version=0;break;case"unknown-field":claim.authority=true;break;case"missing-members":delete claim.members;break;case"path":target="/foreign/"+generation.slice(0,protocol.generationPrefixUnits)+"/node_modules";break;}
  const claimed:boolean=shape(claim),accepted=Boolean(claimed&&target===targetDirectory&&claim.generation.slice(0,protocol.generationPrefixUnits)===generation.slice(0,protocol.generationPrefixUnits)&&claim.bindings.filter((binding:any)=>(binding.sourceDirectory===sourceDirectory||binding.sourceDirectory===neutral)&&binding.targetDirectory===target).length===1);expect(accepted,row.id).toBe(row.accepted);
 }
 expect(classification({kind:"managed",authority:false,readiness:false,contentObserved:false})).toBe(true);
 expect(classification({kind:"managed",authority:true,readiness:false,contentObserved:false})).toBe(false);
 expect([protocol.authority,protocol.readiness,protocol.contentObserved]).toEqual([false,false,false]);
});

test("a detached managed store is classified only for a generation of the declared store and never grants authority",()=>{
 const ajv=new Ajv({strict:true}),rowShape=ajv.compile(schema.$defs.DetachedCase),classification=ajv.compile(schema.$defs.NamespaceClassification),detached=read("📦️workspaces/🧫️fixtures/🔌️detached.json"),store="/workspace/.cache/b/d/m/j",prefix="a".repeat(protocol.generationPrefixUnits),anchor=/^[a-f0-9]+$/;
 for(const row of detached){expect(rowShape(row),row.id).toBe(true);
  const generation=row.mutation==="wrong-generation"?"z".repeat(protocol.generationPrefixUnits):prefix,base=row.mutation==="foreign-store"||row.mutation==="foreign-attached"?"/workspace/foreign":row.mutation==="other-store-depth"?store+"/deeper":store,name=row.mutation==="wrong-name"?"elsewhere":protocol.rootEndpoint,target=[base,generation,name].join("/");
  const accepted=target.split("/").slice(0,-2).join("/")===store&&target.split("/").at(-1)===protocol.rootEndpoint&&anchor.test(target.split("/").at(-2)!);expect(accepted,row.id).toBe(row.accepted);
 }
 expect(classification({kind:"detached",authority:false,readiness:false,contentObserved:false})).toBe(true);
 expect(classification({kind:"detached",authority:false,readiness:true,contentObserved:false})).toBe(false);
});

test("a namespace of another machine state is recognized only with proof that this checkout published it",()=>{
 const ajv=new Ajv({strict:true}),rowShape=ajv.compile(schema.$defs.ForeignStateCase),shape=ajv.compile(source.$defs.SourceOwnerReady),corpus=read("📦️workspaces/🧫️fixtures/🏘️foreign-state.json"),layout="/b/d/m/j",generation="a".repeat(64),prefix=generation.slice(0,protocol.generationPrefixUnits),root="/workspace";
 for(const row of corpus){expect(rowShape(row),row.id).toBe(true);
  const store=row.mutation==="layout"?"/state/elsewhere":"/state"+layout,target=store+"/"+prefix+"/"+protocol.rootEndpoint,shared="/state/b/d/m/"+consumer.directory+"/"+consumer.neutralRoot+"/"+protocol.rootEndpoint;
  const binding={sourceDirectory:row.mutation.startsWith("neutral")?shared:row.mutation==="foreign-binding"?"/other/node_modules":root+"/"+protocol.rootEndpoint,targetDirectory:target};
  const claim:any={version:source.$defs.SourceOwnerReady.properties.version.const,purpose:source.$defs.SourceOwnerReady.properties.purpose.const,scope:protocol.rootScope,generation:row.mutation==="generation"?"e".repeat(64):generation,ownerRelationSha256:"b".repeat(64),groupSha256:"c".repeat(64),recipeSha256:"d".repeat(64),members:[],bindings:[binding],ownerReferences:[],singletons:[],...(row.mutation==="unknown-field"?{authority:true}:{})};
  const record=row.mutation==="neutral"?root:row.mutation==="neutral-foreign-claim"?root+"/other":undefined;
  const receipt=row.mutation!=="missing-receipt"&&shape(claim)&&claim.generation.startsWith(prefix),owned=binding.sourceDirectory===root+"/"+protocol.rootEndpoint||(binding.sourceDirectory===shared&&record===root);
  expect(Boolean(store.endsWith(layout)&&receipt&&owned),row.id).toBe(row.accepted);
 }
});

test("namespace image admission depends on the mount field and unambiguous JSON",()=>{
 const cases=read("📦️workspaces/🧫️fixtures/metadata.json");
 const mounted=read(schema.$defs.Protocol.const.managed.nativeSchema,repository).definitions.ImageProtocol.const.mountDirectory;
 const db=new Database(":memory:");
 try{
  const match=db.query(`select json_extract(?1,'$.definitions.ImageProtocol.const.mountDirectory') is ?2
   and not exists(select 1 from json_tree(?1) where key is not null group by parent,key having count(*)>1) as accepted`);
  for(const row of cases){
   const valid=db.query("select json_valid(?) as valid").get(row.source) as {valid:number};
   const accepted=Boolean(valid.valid&&(match.get(row.source,mounted) as {accepted:number}).accepted);
   expect(accepted,row.id).toBe(row.accepted);
  }
 }finally{db.close();}
});

test("workspace classification preserves runtime schemas when the fixture corpus changes",()=>{
 const db=new Database(":memory:");
 const select=db.query(`select json_extract(?1,'$."$schema"') as dialect,
   json_object('protocol',json_extract(?1,'$."$defs".Protocol'),
     'classification',json_extract(?1,'$."$defs".NamespaceClassification'),
     'observation',json_extract(?1,'$."$defs".NamespaceObservation'),
     'workspace',json_extract(?1,'$."$defs".WorkspaceManifest'),
     'path',json_extract(?1,'$."$defs".WorkspacePath'),
     'package',json_extract(?1,'$."$defs".PackageManifest'),
     'name',json_extract(?1,'$."$defs".PackageName')) as contracts`);
 try{
  const expected=select.get(JSON.stringify(schema));
  for(const row of read("📦️workspaces/🧫️fixtures/policy.json")){
   const modified=structuredClone(schema);
   const parent=row.path.slice(0,-1).reduce((value:any,key:string)=>value[key],modified);
   parent[row.path.at(-1)]=null;
   expect(Bun.deepEquals(select.get(JSON.stringify(modified)),expected),row.id).toBe(row.accepted);
  }
 }finally{db.close();}
});
