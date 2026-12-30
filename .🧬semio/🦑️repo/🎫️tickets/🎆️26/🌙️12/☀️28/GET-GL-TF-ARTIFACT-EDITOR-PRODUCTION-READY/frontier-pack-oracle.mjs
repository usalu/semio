import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
import {parseTree,getNodeValue} from "jsonc-parser";
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/💾️binary/📸️snapshot/📦️pack/frontier-pack.json";
const law=JSON.parse(readFileSync(file,"utf8"));assert(new Ajv().validate({type:"object",required:["source","nodes","events"],properties:{source:{type:"string"},nodes:{type:"array",minItems:1},events:{type:"array",minItems:1}}},law));
const root=parseTree(law.source);const queue=[root], ids=new Map([[root,0]]), nodes=[];
for(let i=0;i<queue.length;i++){const node=queue[i];const add=child=>{const id=queue.length;ids.set(child,id);queue.push(child);return id};switch(node.type){case "object":nodes.push({kind:"object",members:node.children.map(p=>[getNodeValue(p.children[0]),add(p.children[1])])});break;case "array":nodes.push({kind:"array",items:(node.children??[]).map(add)});break;case "boolean":nodes.push({kind:"bool",value:getNodeValue(node)});break;case "number":case "string":nodes.push({kind:node.type,value:getNodeValue(node)});break;case "null":nodes.push({kind:"null"});break;default:throw Error(node.type)}}
const events=[];function visit(node){const id=ids.get(node);events.push([id,null]);if(node.type==="object"){node.children.forEach((p,i)=>{events.push([id,i]);visit(p.children[1]);});}else if(node.type==="array"){for(const child of node.children??[])visit(child);}}visit(root);assert.deepEqual(nodes,law.nodes);assert.deepEqual(events,law.events);console.log("ordered JSON tokens map to independently computed breadth-first Pack node references");
