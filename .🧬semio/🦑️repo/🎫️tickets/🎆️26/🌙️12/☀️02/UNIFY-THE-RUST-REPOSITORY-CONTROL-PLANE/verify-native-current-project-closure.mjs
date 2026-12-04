/** 🧩️ Exercises the shared dependency traversal and exact project assembly independently. */
import assert from "node:assert/strict";
import {pathToFileURL} from "node:url";
const {walkGenerationClosureV1,assembleGenerationStreamV1}=await import(pathToFileURL(process.argv[2]));
const edge=(source,target)=>({source,target,type:"static"});
const owner=(name,targets)=>({name,root:"pkg/"+name,kind:"project",node:{name,root:"pkg/"+name,targets:{}},edges:targets.map(target=>edge(name,target))});
const source=new Map([["p0",owner("p0",["p1"])],["p1",owner("p1",["p0"])],["elsewhere",owner("elsewhere",[])]]);
const visited=[];
const port={has:name=>source.has(name),ownerNames:()=>[...source.keys()],async read(names){visited.push(...names);return names.map(name=>source.get(name));}};
const names=await walkGenerationClosureV1(["p0"],port);
assert.deepEqual([...names],["p0","p1"]);
assert.deepEqual(visited,["p0","p1"]);
const pending={root:"pkg/p1/pending",reason:"unavailable"};
const global={externalNodes:{"npm:source":{name:"npm:source"}, "npm:unused":{name:"npm:unused"}},
 edges:[edge("p1","npm:source"),edge("elsewhere","npm:unused")],
 unavailable:[pending,{root:"pkg/elsewhere/pending",reason:"unrelated"}]};
const stream=assembleGenerationStreamV1({owners:Object.fromEntries(source),generation:3,membership:"a".repeat(64)},{names:[...names]},
 {readGlobal:async()=>global,readFragment:async name=>source.get(name)});
const projects=[];
for await(const [name,node] of stream.nodes())projects.push({name,node});
assert.deepEqual(projects.map(row=>row.name),["p0","p1"]);
const tail=await stream.finish();
assert.equal(tail.generation,3);
assert.deepEqual(tail.unavailable,[pending]);
assert.deepEqual(Object.keys(tail.externalNodes),["npm:source"]);
assert.deepEqual(tail.dependencies,[edge("p0","p1"),edge("p1","npm:source"),edge("p1","p0")]);
const wildcard={...port,async read(){return [owner("p0",["*"])];},ownerNames(){throw Error("bounded owner roster");}};
await assert.rejects(walkGenerationClosureV1(["p0"],wildcard),/bounded owner roster/);
console.log("Shared closure and assembly law passed");
