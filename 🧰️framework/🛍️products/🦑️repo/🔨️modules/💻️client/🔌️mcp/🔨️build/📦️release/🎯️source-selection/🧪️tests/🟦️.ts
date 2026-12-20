import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,realpath,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import type {CargoCompilationGraphV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts";
import {releaseSourceGraphDigestV1,releaseSourceProjectionV1,verifyReleaseSourceSelectionV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};

const sha256=(text:string)=>createHash("sha256").update(text).digest("hex");
const source=fixture.files as Record<string,string>;
const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/ReadSet"});

for(const row of fixture.cases)test(row.name,async()=>{
 const work=await mkdtemp(join(process.env.SEMIO_RELEASE_PROOF_DIRECTORY??tmpdir(),"rp-")),root=await realpath(work);
 try{
  for(const [path,text] of Object.entries(source)){
   const file=join(root,path);await mkdir(dirname(file),{recursive:true});await writeFile(file,text);
  }
  const graph={
   version:1,workspaceRoot:root,roots:["app"],units:fixture.units.map(unit=>({
    id:unit.id,manifest:join(root,"Cargo.toml"),entry:join(root,unit.entry),dependencies:unit.id==="app"?[{unit:"builder",externName:"builder",public:false,noprelude:false}]:[],
    provenance:{kind:row.change==="external"&&unit.id==="builder"?"external-path":"workspace"},
    sourceInputs:unit.static.map(path=>({path:join(root,path),digest:sha256(source[path]!),bytes:Buffer.byteLength(source[path]!)})),
    planningDigest:sha256("plan"),compilationDigest:sha256(unit.id),
   })),
  } as unknown as CargoCompilationGraphV1;
  const [manifest,lock,configuration,toolchain,...releaseInputs]=fixture.declared.map(path=>({
   path:join(root,path),digest:sha256(row.change==="lock-digest"&&path==="Cargo.lock"?"other settled lock":source[path]!),
  }));
  const selection={root,graph,recipe:{digest:sha256("recipe"),manifest:manifest!,lock:lock!,configuration:configuration!,toolchain:toolchain!,releaseInputs}};
  const file=(path:string)=>({path,sha256:sha256(source[path]!),executable:false});
  const extents=[
   ...Object.keys(source).filter(path=>!fixture.directories.some(dir=>path.startsWith(dir+"/"))).map(path=>({path,kind:"file",present:true,files:[file(path)]})),
   ...fixture.directories.map(path=>({path,kind:"directory",present:true,files:Object.keys(source).filter(file=>file.startsWith(path+"/")).map(file)})),
   ...fixture.absent.map(path=>({path,kind:"file",present:false,files:[]})),
  ];
  const witness={version:1,graph:releaseSourceGraphDigestV1(graph),recipe:selection.recipe.digest,metadataManifests:[...fixture.metadataManifests],
   extents,units:fixture.units.map(unit=>({id:unit.id,inputs:unit.inputs,generated:sha256(unit.generated)}))};
  expect(validate(witness)).toBe(true);
  switch(row.change){
   case "lock":witness.extents=witness.extents.filter(extent=>extent.path!=="Cargo.lock");break;
   case "metadata":{const support=witness.extents.find(extent=>extent.path==="support")!;support.files=support.files.filter(file=>file.path!=="support/manifest.toml");break;}
   case "include":{const support=witness.extents.find(extent=>extent.path==="support")!;support.files=support.files.filter(file=>file.path!=="support/runtime.txt");break;}
   case "absence":witness.extents=witness.extents.filter(extent=>extent.present);break;
   case "unit":witness.units.pop();break;
   case "graph":witness.graph=sha256("another graph");break;
   case "recipe":witness.recipe=sha256("another recipe");break;
   case "case":witness.extents.push({path:"Src/extra",kind:"file",present:false,files:[]});break;
   case "listing":await writeFile(join(root,"src/extra"),"unrecorded");break;
  }
  let reads=0;
  const actual=await verifyReleaseSourceSelectionV1(selection,{physical:root,signal:new AbortController().signal,require:()=>{},async read(){
   const next=structuredClone(witness);
   if(++reads===2){
    if(row.change==="generated")next.units[1]!.generated=sha256("changed generated owner witness");
    if(row.change==="bytes")await writeFile(join(root,"src/child.rs"),"changed after discovery");
   }
   return next;
  }});
  expect(actual!==undefined).toBe(row.selected);
  if(actual){
   expect(actual.closure).toEqual(fixture.expectedClosure);
   expect(actual.extents.some(extent=>extent.path==="local.override"&&!extent.present)).toBe(true);
   const reversed={...witness,extents:[...witness.extents].reverse(),units:[...witness.units].reverse()};
   expect(releaseSourceProjectionV1(selection,reversed)?.digest).toBe(actual.digest);
  }
 }finally{await rm(work,{recursive:true,force:true});}
});
