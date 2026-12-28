import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
import Parser from "web-tree-sitter";
const root="/Users/ueli/Documents/semio/🌎️hub/💡️inference/🏃️runtime";
const rows=readFileSync(root+"/🧭️job-types-and-port/🧪️tests/🔣️pause.csv","utf8").trim().split("\n").map(line=>{const [action,expected]=line.split(",");return {action,expected}});
const schema={type:"array",minItems:4,maxItems:4,items:{type:"object",additionalProperties:false,required:["action","expected"],properties:{action:{enum:["rollback","commit","resume","busy"]},expected:{enum:["open","parked","busy"]}}}};assert(new Ajv({strict:true}).validate(schema,rows));
let parked=false;for(const {action,expected} of rows){let actual;switch(action){case "rollback":assert(!parked);actual="open";break;case "commit":assert(!parked);parked=true;actual="parked";break;case "resume":assert(parked);parked=false;actual="open";break;case "busy":assert(!parked);actual="busy";break;}assert.equal(actual,expected)}
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("/Users/ueli/Documents/semio/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));for(const file of ["🧭️job-types-and-port/🦀️.rs","🧭️job-types-and-port/🧪️tests/🦀️.rs","🏭️inference-runtime/🦀️.rs","📜️contract/🦀️.rs","🦀️.rs"]){const source=readFileSync(root+"/"+file,"utf8"),tree=parser.parse(source);assert(tree&&!tree.rootNode.hasError(),file);if(file.includes("inference-runtime/🦀️.rs"))assert(source.includes("self.supervisor.runs_paused()"));}
console.log("PASS shared run-pause corpus (Ajv + independent model), Rust syntax and live admission seam");
