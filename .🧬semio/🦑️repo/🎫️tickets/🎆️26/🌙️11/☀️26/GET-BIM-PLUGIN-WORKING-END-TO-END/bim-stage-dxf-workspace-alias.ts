import assert from "node:assert/strict";
import { lstat, readFile, writeFile } from "node:fs/promises";
import { isAbsolute, join, posix } from "node:path";
import Ajv from "ajv";
import schema from "./bim-source-layer-review.schema.json";
import { runtimeParseTomlV1 } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";

const sha=(body:Uint8Array|string)=>Bun.SHA256.hash(body,"hex");
const owner="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.toml";
const target="🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust/Cargo.toml";
const dependency="semio-framework-value";
const originalPin="38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c";
const parentPin="94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const ownerPin="659af9b5ef0c8ec9cd2b3bc772e9e294f9c6ee7aa92b4f015156cae62ef4d067";
const targetPin="c81b8d51eac2fa5d100d7ca71d4aa733558c6ead06dfa1bf0bb4d8b7209e5949";
const dxFMemberPin="4f2d3ec812ce1abd493ae8bc96520925fade1000a9d219ec802e8fba85df5a83";
const later=[
  ["🗑️generated/bim-dxf-mounted-cancel-merged.json","5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0"],
  ["bim-dxf-history-limit-layer-review.json","4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3"],
  ["bim-ifc-header-preview-shared-layer-review.json","05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5"],
  ["🗑️generated/bim-release-review-r09-ifc-9b1f5bbd5b0c32e7c70e.json","9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69"],
  ["bim-tooling-projection-layer-review.json","10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b"],
] as const;
type Row={stage:"guest"|"host";path:string;before:string|null;after:string;source?:"live"|"object"};
type Review={schema:string;changes:Row[];dependencyMode?:"cargo"};
const parse=(bytes:Uint8Array)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));

/** 🧩 Derives a reviewed Cargo layer with the missing alias in the DXF member's declared workspace. */
export async function deriveBimDxfWorkspaceAliasReviewV1(folder:string,signal:AbortSignal){
  const root=join(folder,"🗑️generated");
  const read=async(path:string,pin:string)=>{
    signal.throwIfAborted();
    assert.ok((await lstat(path)).isFile(),"Expected a physical review input");
    const bytes=await readFile(path,{signal});
    assert.equal(sha(bytes),pin,"Review input changed: "+path);
    return bytes;
  };
  const existing=parse(await read(join(folder,"bim-dxf-cargo-layer-review-1739.json"),originalPin)) as Review;
  assert.ok(existing.dependencyMode==="cargo"&&existing.changes.length===23&&!existing.changes.some(row=>row.path===owner));
  const parent=parse(await read(join(root,"bim-candidate-source-1625.json"),parentPin));
  const sourceRoot=parent.root as string;
  assert.ok(parent.schema==="semio.bim.candidate-source/v1"&&isAbsolute(sourceRoot),"Expected the frozen 1625 source");
  const dxF=existing.changes.find(row=>row.after===dxFMemberPin);
  assert.ok(dxF?.before&&dxF.source==="object"&&dxF.path.endsWith("/Cargo.toml"),"Expected the exact DXF member edit");
  await read(join(sourceRoot,dxF.path),dxF.before);
  const member=runtimeParseTomlV1((await read(join(root,"sheet-objects",dxFMemberPin),dxFMemberPin)).toString("utf8")) as any;
  assert.equal(posix.normalize(posix.join(posix.dirname(dxF.path),member.package.workspace,"Cargo.toml")),owner);
  assert.equal(member.dependencies[dependency].workspace,true);
  for(const [path,pin] of later)assert.ok(!(parse(await read(join(folder,path),pin)) as Review).changes.some(row=>row.path===owner),"Later source review already changes BIM workspace: "+path);
  const value=runtimeParseTomlV1((await read(join(sourceRoot,target),targetPin)).toString("utf8")) as any;
  assert.equal(value.package.name,dependency);
  const original=(await read(join(sourceRoot,owner),ownerPin)).toString("utf8");
  const aliases=(runtimeParseTomlV1(original) as any).workspace.dependencies;
  assert.ok(!Object.hasOwn(aliases,dependency),"BIM workspace already declares the dependency");
  const marker="[workspace.dependencies.semio-framework-artifact-reference]";
  assert.equal(original.split(marker).length,2,"BIM workspace layout changed");
  const relativePath=posix.relative(posix.dirname(owner),posix.dirname(target));
  const manifest=original.replace(marker,`[workspace.dependencies.${dependency}]\npath = "${relativePath}"\n\n${marker}`);
  const row:Row={stage:"guest",path:owner,before:ownerPin,after:sha(manifest),source:"object"};
  const review={...existing,changes:[...existing.changes,row]};
  const validate=new Ajv({allErrors:true,strict:false}).compile(schema);
  assert.ok(validate(review),JSON.stringify(validate.errors));
  return {sourceRoot,manifest,row,review};
}

async function publish(path:string,body:string,signal:AbortSignal){
  signal.throwIfAborted();
  try{await writeFile(path,body,{flag:"wx",signal});}
  catch(error){
    if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
    assert.ok((await lstat(path)).isFile());
    assert.equal((await readFile(path,{signal})).toString("utf8"),body,"Review output has different bytes");
  }
}

if(import.meta.main){
  const controller=new AbortController(),{signal}=controller;
  const cancel=()=>controller.abort(new Error("DXF workspace repair cancelled"));
  process.once("SIGINT",cancel);
  process.once("SIGTERM",cancel);
  try{
    assert.equal(process.argv.length,2,"The repair only accepts the independently pinned source");
    const folder=import.meta.dirname,output=join(folder,"🗑️generated");
    const result=await deriveBimDxfWorkspaceAliasReviewV1(folder,signal);
    const bytes=JSON.stringify(result.review,null,2)+"\n";
    const pin=sha(bytes),path=join(output,"bim-dxf-cargo-layer-review-1739-repaired-"+pin.slice(0,20)+".json");
    await publish(join(output,"sheet-objects",result.row.after),result.manifest,signal);
    await publish(path,bytes,signal);
    console.log(JSON.stringify({path,pin,manifest:result.row,changes:result.review.changes.length,selected:false}));
  }finally{process.off("SIGINT",cancel);process.off("SIGTERM",cancel);}
}
