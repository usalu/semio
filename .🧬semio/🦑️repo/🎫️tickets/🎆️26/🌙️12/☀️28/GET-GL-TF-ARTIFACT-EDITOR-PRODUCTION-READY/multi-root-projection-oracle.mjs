import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
import { parseTree, getNodeValue } from "jsonc-parser";
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/💾️binary/📸️snapshot/📦️pack/borrowed-multi-root.json";
const law=JSON.parse(readFileSync(file,"utf8"));
const schema={type:"object",required:["roots"],properties:{roots:{type:"array",minItems:3,items:{type:"object",required:["owner","field","source","members","visits"],properties:{owner:{type:"string"},field:{enum:["extras","extensions"]},source:{type:"string"},members:{type:"array"},visits:{type:"array",minItems:1,items:{type:"object",required:["path","text"],properties:{path:{type:"array",minItems:1,items:{type:"integer",minimum:0}},text:{type:"string"}}}}}}}}};
assert(new Ajv().validate(schema,law));
for(const root of law.roots){
 const tree=parseTree(root.source);assert.equal(tree.type,"object");
 assert.deepEqual(tree.children.map(p=>[getNodeValue(p.children[0]),getNodeValue(p.children[1])]),root.members);
 for(const visit of root.visits){let node=tree;for(const index of visit.path){node=node.type==="object"?node.children[index].children[1]:node.children[index];assert(node);}assert.equal(node.type,"string");assert.equal(getNodeValue(node),visit.text);}
}
assert.equal(law.roots[0].members[0][0],law.roots[0].members[1][0]);
console.log("multi-root metadata paths and duplicate names agree with jsonc-parser");
