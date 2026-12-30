import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
import {parseTree,getNodeValue} from "jsonc-parser";
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/💾️binary/📸️snapshot/📦️pack/borrowed-frontier.json";
const law=JSON.parse(readFileSync(file,"utf8"));
assert(new Ajv().validate({type:"object",required:["source","tree","tokens"],properties:{source:{type:"string"},tree:{type:"object"},tokens:{type:"array",minItems:1,items:{type:"array"}}}},law));
const tokens=[];
function walk(node){switch(node.type){case "object":tokens.push(["object",node.children.length]);for(const prop of node.children){tokens.push(["key",getNodeValue(prop.children[0])]);walk(prop.children[1]);}break;case "array":tokens.push(["array",node.children?.length??0]);for(const child of node.children??[])walk(child);break;case "string":case "number":case "boolean":tokens.push([node.type==="boolean"?"bool":node.type,getNodeValue(node)]);break;case "null":tokens.push(["null"]);break;default:throw Error(node.type)}}
const tree=parseTree(law.source);walk(tree);assert.deepEqual(tokens,law.tokens);
function model(value){if(value&&typeof value==="object"&&!Array.isArray(value)){if(value.object)return ["object",value.object.map(([k,v])=>[k,model(v)])];if(value.array)return ["array",value.array.map(model)];}return value;}
function fromTree(node){if(node.type==="object")return ["object",node.children.map(p=>[getNodeValue(p.children[0]),fromTree(p.children[1])])];if(node.type==="array")return ["array",(node.children??[]).map(fromTree)];return getNodeValue(node);}
assert.deepEqual(model(law.tree),fromTree(tree));const deep="[".repeat(law.deepDepth)+"null"+"]".repeat(law.deepDepth);assert(parseTree(deep));assert.doesNotThrow(()=>JSON.parse(deep));console.log("frontier ordered tokens and duplicate members agree with jsonc-parser");
