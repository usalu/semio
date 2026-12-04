/** 📖 Refresh only the operation help pages covered by this change. */
import assert from "node:assert/strict";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {readFileSync,writeFileSync} from "node:fs";

const root=process.env.SEMIO_WORKSPACE_ROOT;
const directory=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations");
const fixture=join(directory,"🧪️tests/🧫️fixtures/📖️help/🔣️.json");
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const contract=read(join(directory,"🔣️catalog.json"));
const checked=read(fixture);
const {renderBuildHelpV1,readBuildHelpRequestV1}=await import(pathToFileURL(join(directory,"📖️help/🟦️.ts")).href);
const pages=["root",...contract.operations.flatMap(row=>[row.name,...(row.subcommands??[]).map(sub=>row.name+" "+sub.name)])];
for(const language of contract.languages){
 const old=checked.snapshots[language];
 checked.snapshots[language]=Object.fromEntries(pages.map(page=>{
  const rendered=renderBuildHelpV1(contract,readBuildHelpRequestV1(contract,page==="root"?[]:page.split(" ")),language).split("\n");
  if(page!=="root"&&!page.startsWith("fleet")&&page!=="capacity"&&page!=="capacity run")assert.deepEqual(old[page],rendered,page);
  return [page,rendered];
 }));
}
writeFileSync(fixture,JSON.stringify(checked,null,2)+"\n");
