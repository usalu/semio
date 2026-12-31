/** 📖️ Whether the lock of one workspace fits: the gate's reading (a line the lock lacks) and the surplus lines (a line the lock has and no manifest declares).
 * @see ../../🧩️change-group/🚦️gate/🦀️crates/🟦️.ts */
import {posix} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";
import {gateCratesV1,gateLockGapsV1,gateLockLineV1,type GateTreeV1} from "../../🧩️change-group/🚦️gate/🦀️crates/🟦️.ts";
import type {LockGapV1,LockReadingV1} from "../🟦️.ts";

const lockOfManifest=(manifest:string):string=>posix.join(posix.dirname(manifest),"Cargo.lock"),manifestOf=(folder:string):string=>posix.join(folder,"Cargo.toml");

/** 🔍️ The lines a lock has and no manifest declares, so a lock that arrived before its manifest is seen too. */
export function lockSurplusV1(tree:GateTreeV1,folder:string):readonly LockGapV1[]{
 const crates=gateCratesV1(tree),home=folder==="."?"":folder,lock=posix.join(folder,"Cargo.lock");
 const declared=new Map<string,{manifest:string;names:Set<string>}>(),seen=new Set<string>(),todo=[...crates.members(home)];
 while(todo.length){
  const directory=todo.pop()!,name=crates.manifest(directory)?.name;
  if(seen.has(directory)||name===undefined)continue;
  seen.add(directory);
  const row=declared.get(name)??{manifest:posix.join(directory,"Cargo.toml"),names:new Set<string>()};
  for(const need of crates.needs(directory)){row.names.add(need.name);if(need.directory!==undefined)todo.push(need.directory);}
  declared.set(name,row);
 }
 const blocks=((runtimeParseTomlV1(tree.text(lock)??"") as {package?:{name:string;source?:string;dependencies?:string[]}[]}).package??[]);
 return blocks.flatMap(block=>{
  const row=block.source===undefined?declared.get(block.name):undefined;
  return row?(block.dependencies??[]).map(reference=>reference.split(" ")[0]!).filter(name=>!row.names.has(name)).map(name=>({manifest:row.manifest,lock,line:`surplus "${name}" in the dependencies of ${block.name}`})):[];
 });
}

/** 📖️ Whether the lock of one workspace fits, by the gate's reading and the surplus lines; a file that cannot be read is said, never judged. */
export function lockReadingV1(tree:GateTreeV1,folder:string):LockReadingV1{
 const manifest=manifestOf(folder);
 try{
  for(const path of [manifest,lockOfManifest(manifest)])runtimeParseTomlV1(tree.text(path)!);
  return {gaps:[...gateLockGapsV1(manifest,tree).map(gap=>({manifest:gap.manifest,lock:gap.lock,line:gateLockLineV1(gap)})),...lockSurplusV1(tree,folder)]};
 }catch(error){return {gaps:[],unread:String((error as Error).message??error).slice(0,200)};}
}
