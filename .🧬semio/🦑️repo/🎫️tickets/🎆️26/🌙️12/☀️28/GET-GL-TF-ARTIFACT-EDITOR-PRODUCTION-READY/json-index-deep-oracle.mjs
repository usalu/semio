import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {parseTree} from "jsonc-parser";
import Ajv from "ajv";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/💾️binary/📸️snapshot/📦️pack";
const law=JSON.parse(readFileSync(`${root}/borrowed-index-deep.json`,"utf8"));
const schema={type:"object",additionalProperties:false,required:["depth","depths","index","missing","leaf"],properties:{depth:{type:"integer",minimum:65},depths:{type:"array",minItems:2,items:{type:"integer",minimum:0}},index:{const:0},missing:{const:2},leaf:{type:"string"}}};
const valid=new Ajv().compile(schema);assert.ok(valid(law),JSON.stringify(valid.errors));
let value=law.leaf;for(let level=law.depth-1;level>=0;level--)value=[value,level%2===0];
const wire=JSON.stringify(value), errors=[];const tree=parseTree(wire,errors);assert.deepEqual(errors,[]);const plain=JSON.parse(wire);
for(const depth of law.depths){let node=tree,actual=plain;for(let i=0;i<depth;i++){assert.equal(node.type,"array");assert.equal(node.children.length,2);node=node.children[law.index];actual=actual[law.index];}
 if(depth===law.depth){assert.equal(node.type,"string");assert.equal(node.value,law.leaf);assert.equal(actual,law.leaf);}else{assert.equal(node.type,"array");assert.equal(node.children[1].value,depth%2===0);assert.equal(actual[1],depth%2===0);}}
console.log(`jsonc-parser and JSON.parse agreed at ${law.depths.length} depths of a ${law.depth}-level sibling tree`);
