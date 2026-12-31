import assert from "node:assert/strict";
import { realpath } from "node:fs/promises";
import { dirname,isAbsolute,join,relative,resolve,sep } from "node:path";
import { landBindDependenciesV1,type LandBindingMutationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";

type Request=Readonly<{
  workspace:string; lane:string; signal:AbortSignal; bindings:ReadonlyMap<string,string>;
  relocations:ReadonlyMap<string,string>; oldLinks:readonly string[];
  firstParty:(projection:readonly LandBindingMutationV1[])=>Promise<ReadonlyMap<string,string>>;
}>;
const coordinate=(path:string)=>path.split("/").every(part=>part&&part!=="."&&part!=="..")&&!/[\\:\u0000-\u001f]/u.test(path);
const offset=(root:string,path:string)=>{const part=relative(root,path);return !isAbsolute(part)&&part!==".."&&!part.startsWith(".."+sep)?part:undefined;};

/** 🔗 Relocates only native-issued bindings into a build lane and returns the exact projected link inventory. */
export async function bindBimBuildLaneV1(request:Request):Promise<readonly LandBindingMutationV1[]>{
  const {workspace,lane,signal,bindings,oldLinks,relocations}=request;
  signal.throwIfAborted();
  assert.ok(resolve(workspace)===workspace&&resolve(lane)===lane&&workspace!==lane&&await realpath(workspace)===workspace&&await realpath(lane)===lane,
    "Distinct physical BIM workspace and build lane required");
  assert.ok(bindings.size&&relocations.size,"Issued candidate bindings and materialized providers required");
  const relocated=await Promise.all([...relocations.values()].map(async target=>{
    assert.ok(resolve(target)===target&&await realpath(target)===target&&offset(lane,target)===undefined&&offset(workspace,target)===undefined,
      "Materialized provider must be a separate physical directory");
    return target;
  }));
  assert.equal(new Set(relocated).size,relocated.length,"Duplicate materialized provider");
  const folders:string[]=[];
  for(const [path,target] of bindings){
    signal.throwIfAborted();
    const relativePath=offset(workspace,path)?.split(sep).join("/");
    const folder=offset(workspace,dirname(path));
    assert.ok(resolve(path)===path&&relativePath&&coordinate(relativePath)&&relativePath.split("/").at(-1)==="node_modules"&&folder!==undefined&&
      [...relocations.keys()].some(provider=>offset(provider,target)!==undefined)&&await realpath(path)===target,
      "Candidate dependency link differs from its issued binding");
    const parent=join(lane,folder);
    assert.ok(parent.length+13<=255&&await realpath(parent)===parent,"Expected bounded physical build binding parent");
    folders.push(folder);
  }
  const projection:LandBindingMutationV1[]=[];
  for(const folder of folders){
    signal.throwIfAborted();
    landBindDependenciesV1(workspace,lane,undefined,folder,undefined,projection,relocations);
  }
  const paths=new Set(projection.map(row=>row.path));
  assert.equal(paths.size,projection.length,"Duplicate build binding inventory entry");
  for(const path of oldLinks){
    assert.ok(coordinate(path)&&path.split("/").at(-1)==="node_modules","Invalid captured dependency coordinate");
    if(!paths.has(path))projection.push({kind:"removed",path});
  }
  projection.sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)));
  const firstParty=await request.firstParty(projection);
  const seen=new Set<string>();
  for(const entry of projection)if(entry.kind==="link"){
    signal.throwIfAborted();
    const target=await realpath(join(lane,entry.path)),candidate=firstParty.get(entry.path);
    if(candidate!==undefined){
      assert.ok(coordinate(candidate)&&offset(lane,target)!==undefined&&target===await realpath(join(lane,candidate)),
        "Build package differs from the issued first-party owner");
      seen.add(entry.path);
    }else assert.ok(relocated.some(provider=>offset(provider,target)!==undefined),"Build dependency escapes its materialized provider");
  }
  assert.equal(seen.size,firstParty.size,"Missing issued first-party build package");
  return projection;
}
