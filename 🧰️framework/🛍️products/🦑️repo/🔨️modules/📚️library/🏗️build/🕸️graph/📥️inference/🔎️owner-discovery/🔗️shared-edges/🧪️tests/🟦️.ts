/** 🧪️ Contract: a module is read once per role however many targets reach it, and every target still reaches and demands exactly what its own walk would. Cases `./🔣️.json`, oracle `./🐍️.py`.
 * @see ../🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {createSharedModuleEdgesV1} from "../🟨️.mjs";
import fixture from "./🔣️.json";

test("shared module edges reach what a walk per target reaches with one read per module, equal to an independent model",async()=>{
 const shared=createSharedModuleEdgesV1<string>(async file=>(fixture.modules as Record<string,string[]>)[file]!);
 const reached:Record<string,string[]>={},generated:Record<string,string[]>={};let walked=0;
 for(const [target,entries] of Object.entries(fixture.targets)){
  const seen=new Set<string>(),made=new Set<string>(),pending=[...entries];
  while(pending.length){
   const file=pending.pop()!;if(seen.has(file))continue;seen.add(file);
   for(const edge of await shared.of(file,"compile"))if(edge.startsWith("@generated/"))made.add(edge);else pending.push(edge);
  }
  reached[target]=[...seen].sort();generated[target]=[...made].sort();walked+=seen.size;
 }
 const result={reads:shared.reads(),readsPerTargetWalk:walked,reached,generated};
 expect(result).toEqual(fixture.expected);
 const model=spawnSync("python3",["-I",join(dirname(fileURLToPath(import.meta.url)),"🐍️.py")],{input:JSON.stringify(fixture)});
 expect(model.stderr.toString()).toBe("");
 expect(JSON.parse(model.stdout.toString())).toEqual(result);
});

test("the same module in another role is read again",async()=>{
 const roles:string[]=[],shared=createSharedModuleEdgesV1<string>(async(_file,role)=>{roles.push(role);return [];});
 await shared.of("a.ts","compile");await shared.of("a.ts","command");await shared.of("a.ts","compile");
 expect(roles).toEqual(["compile","command"]);
});
