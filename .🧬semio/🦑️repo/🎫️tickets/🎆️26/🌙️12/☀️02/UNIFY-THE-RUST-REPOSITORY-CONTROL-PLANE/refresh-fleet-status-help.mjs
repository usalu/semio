import { strict as assert } from "node:assert";
import { readFileSync,writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const root=process.argv[2];
const operations=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations");
const {renderBuildHelpV1,readBuildHelpRequestV1}=await import(pathToFileURL(join(operations,"📖️help/🟦️.ts")).href);
const catalogue=JSON.parse(readFileSync(join(operations,"🔣️catalog.json"),"utf8"));
const path=join(operations,"🧪️tests/🧫️fixtures/📖️help/🔣️.json");
const help=readFileSync(path,"utf8");let index=0;
const updated=help.replace(/^      "fleet status": \[\n(?:        .*\n)+      \]/gm,()=>{
 const language=catalogue.languages[index++];
 const lines=renderBuildHelpV1(catalogue,readBuildHelpRequestV1(catalogue,["fleet","status"]),language).split("\n");
 return '      "fleet status": [\n'+lines.map(line=>"        "+JSON.stringify(line)).join(",\n")+"\n      ]";
});
assert.equal(index,catalogue.languages.length);
writeFileSync(path,updated);
