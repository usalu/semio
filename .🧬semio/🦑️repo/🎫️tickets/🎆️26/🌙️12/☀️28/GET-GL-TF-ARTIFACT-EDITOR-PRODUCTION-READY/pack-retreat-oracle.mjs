import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
import { parseTree, findNodeAtLocation, getNodeValue } from "jsonc-parser";
const file = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/💾️binary/📸️snapshot/📦️pack/borrowed-path-retreat.json";
const law = JSON.parse(readFileSync(file, "utf8"));
const schema = {type:"object",required:["root","visits","retreats"],additionalProperties:false,properties:{root:{type:"array"},visits:{type:"array",minItems:2,items:{type:"object",required:["path","value"],additionalProperties:false,properties:{path:{type:"array",minItems:1,items:{type:"integer",minimum:0}},value:{type:"string"}}}},retreats:{type:"array",items:{type:"integer",minimum:1}}}};
assert(new Ajv().validate(schema, law));
const tree = parseTree(JSON.stringify(law.root));
assert.equal(law.retreats.length,law.visits.length-1);
for (const [i, visit] of law.visits.entries()) {
 assert.equal(getNodeValue(findNodeAtLocation(tree,visit.path)),visit.value);
 if (i) {const previous=law.visits[i-1].path;const n=law.retreats[i-1];assert.deepEqual(previous.slice(0,previous.length-n),visit.path.slice(0,previous.length-n));assert.notEqual(previous[previous.length-n],visit.path[previous.length-n]);}
}
console.log("retreat fixture schema and sibling traversal agree");
