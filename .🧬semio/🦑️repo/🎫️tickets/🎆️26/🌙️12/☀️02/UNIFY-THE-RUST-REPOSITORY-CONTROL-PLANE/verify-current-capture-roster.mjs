/** 🗂️ Compares the shared Source roster to the previous isolated retained roster. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,relative,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";

const [root,witness]=process.argv.slice(2);
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const inference=join(library,"🏗️build/🕸️graph/📥️inference");
const from=(path)=>import(pathToFileURL(join(inference,path)).href);
const {implementationAuthorityFilesV1,ignoredImplementationSectionsV1,producerComponentSourceFilesV1}=await from("♻️revision/📋️roster/🟨️.mjs");
const coordinates=await from("📍️coordinates/📋️paths/🟨️.mjs");
const {readComponentRoster}=await from("🪢️revision-graph/🟨️.mjs");
const {default:managers}=await import(pathToFileURL(join(library,"⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs")).href);
const old=JSON.parse(readFileSync(witness,"utf8"));
const read=path=>JSON.parse(readFileSync(join(inference,path),"utf8"));
const roster=readComponentRoster(read("🗂️components/🔣️.json"));
const paths=[...new Set([
 ...producerComponentSourceFilesV1(pathToFileURL(join(inference,"🟨️.mjs")),roster,managers.sourceFilesV1()),
 ...implementationAuthorityFilesV1().filter(name=>!name.endsWith("taxonomy.json")).map(name=>resolve(library,name)),
])];
const normalized=path=>relative(root,path).split(sep).join("/");
const additional=new Set([
 normalized(join(inference,"♻️revision/📋️roster/🟨️.mjs")),
 normalized(join(inference,"📍️coordinates/📋️paths/🟨️.mjs")),
]);
assert.equal(coordinates.LIBRARY_ROOT,library);
assert.deepEqual(roster.map(row=>row.name),old.roster.components);
assert.deepEqual(paths.map(normalized).filter(path=>!additional.has(path)),old.raw.slice(old.roster.graph).map(row=>row.path));
assert.equal(paths.length,old.roster.producer+additional.size);
for(const row of old.raw.slice(old.roster.graph)){
 assert.deepEqual(ignoredImplementationSectionsV1(relative(library,join(root,row.path))),row.fact.ignore);
}
console.log(JSON.stringify({version:1,components:roster.length,retainedRows:old.roster.producer,additional:[...additional],actualRows:paths.length}));
