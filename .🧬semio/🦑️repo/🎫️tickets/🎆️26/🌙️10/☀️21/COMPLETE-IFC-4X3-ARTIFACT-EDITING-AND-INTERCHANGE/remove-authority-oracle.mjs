import {readFileSync} from "node:fs";
import {createRequire} from "node:module";
const Ajv=createRequire(process.cwd()+"/package.json")("ajv");
const file="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/✏️editor/remove-authority-refusal-cases.json";
const rows=JSON.parse(readFileSync(file,"utf8"));
const valid=new Ajv().compile({type:"object",required:["path"],properties:{path:{type:"string"}},not:{anyOf:[{required:["canonicalRevision"]},{required:["publicationRevision"]},{required:["entityId"]}]}});
for(const row of rows)if(valid(row.args)!==row.accepted)throw Error(row.name);
console.log(`independent AJV refusal oracle passed ${rows.length} cases`);
