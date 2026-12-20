import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
const cases=JSON.parse(readFileSync(new URL("./sealed-file-cases.json",import.meta.url),"utf8"));
const schema=JSON.parse(readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧬️schema/🔣️.json","utf8"));
const valid=new Ajv({strict:false}).compile({$ref:"#/definitions/SealedCode",definitions:schema.definitions});
for(const c of cases){
 const seal={version:1,digest:"a".repeat(64),createdMs:1,moduleRoot:"module",files:c.listed.map(path=>({path,bytes:0,sha256:"b".repeat(64),executable:true})),...(c.invalidSeal?{extra:true}:{})};
 const safe=c.path.length>0&&c.path.length<=240&&!c.path.includes("\\")&&c.path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
 const actual=!!valid(seal)&&safe&&c.present&&seal.files.some(file=>file.path===c.path);
 assert.equal(actual,c.expected,c.name);
}
console.log(`Ajv sealed-file oracle: ${cases.length} cases passed`);
