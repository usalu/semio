import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {parseTree} from "jsonc-parser";
import Ajv from "ajv";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/💾️binary/📸️snapshot/📦️pack";
const read=name=>JSON.parse(readFileSync(`${root}/${name}`,"utf8"));
const law=read("borrowed-index-budget.json"), source=read("borrowed-index.json");
const valid=new Ajv().compile({type:"object",additionalProperties:false,required:["nodes","deniedWork","maxTurnWork"],properties:{nodes:{type:"integer",minimum:1},deniedWork:{const:0},maxTurnWork:{type:"integer",minimum:1}}});
assert.ok(valid(law),JSON.stringify(valid.errors));
const tree=parseTree(source.wire);assert.ok(tree);
const queue=[tree],names=[];
for(let i=0;i<queue.length;i++){
 const node=queue[i];
 if(node.type==="object"){
  const properties=node.children??[];
  if(i===0)names.push(...properties.map(property=>property.children[0].value));
  queue.push(...properties.map(property=>property.children[1]));
 }else if(node.type==="array")queue.push(...(node.children??[]));
}
assert.deepEqual(names,source.rootNames);assert.equal(queue.length,law.nodes);
console.log(`jsonc-parser preserved duplicate keys and found ${queue.length} breadth-first nodes; Ajv accepted budget law`);
