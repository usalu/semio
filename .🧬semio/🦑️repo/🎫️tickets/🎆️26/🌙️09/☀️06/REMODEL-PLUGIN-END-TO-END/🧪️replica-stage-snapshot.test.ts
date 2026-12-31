import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import inventory from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/🔣️.json" with {type:"json"};
import {snapshotExcludedV1,snapshotEnumerateV1,snapshotCopyConvergedV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
test("only reserved replica stage files are omitted from snapshot",async()=>{
const fixture=JSON.parse(await readFile(new URL("./🧫️replica-stage-names.json",import.meta.url),"utf8"));
expect(new Ajv().validate({type:"object",required:["cases"],properties:{cases:{type:"array",minItems:12,items:{type:"object",required:["name","directory","excluded"],properties:{name:{type:"string"},directory:{type:"boolean"},excluded:{type:"boolean"}}}}}},fixture)).toBe(true);
const ajv=new Ajv({strict:false});const valid=ajv.compile({...inventory,$ref:"#/definitions/ReplicaStagingName"});
for(const row of fixture.cases){expect(snapshotExcludedV1(row.name,row.directory)).toBe(row.excluded);if(!row.directory&&!row.name.endsWith("\n"))expect(valid(row.name)).toBe(row.excluded);}
});

test("real source survives stage disappearance and retries an actual edit",()=>{
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const parent=mkdtempSync(join(generated,"stage-law-")),live=join(parent,"live"),held=join(parent,"held");
try{
 const dir=join(live,"🧰️framework","shell"),actual=join(dir,"🟦️.tsx"),stage=join(dir,".🟦️.tsx.set-1798657703509-000000-g1-m21");
 mkdirSync(dir,{recursive:true});mkdirSync(held);writeFileSync(actual,"original");writeFileSync(stage,"transient");
 const paths=snapshotEnumerateV1(live,[]);expect(paths.has("🧰️framework/shell/🟦️.tsx")).toBe(true);expect(paths.has("🧰️framework/shell/.🟦️.tsx.set-1798657703509-000000-g1-m21")).toBe(false);
 let attempts=0;const result=snapshotCopyConvergedV1(live,held,"🧰️framework/shell/🟦️.tsx",3,()=>{if(++attempts===1){rmSync(stage);writeFileSync(actual,"genuine source changed");}});
 expect(attempts).toBe(2);expect(result?.churned).toBe(false);expect(readFileSync(join(held,"🧰️framework/shell/🟦️.tsx"),"utf8")).toBe("genuine source changed");
}finally{rmSync(parent,{recursive:true,force:true});}
});
