/** 🧾️ Produces an independent retained SHA and ordering oracle for the real physical graph roster. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [root,previous]=process.argv.slice(2);
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const graph=join(library,"🏗️build/🕸️graph"),inference=join(graph,"📥️inference");
const rosterPath="🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json";
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const contract=read(join(library,rosterPath)),baseline=read(previous);
const preflight="🏗️build/🕸️graph/🚦️current/🛂️preflight/🟦️.ts";
assert.deepEqual(contract.graphSelf,baseline.graphSelf.flatMap(path=>path.endsWith("🕰️host/🟦️.ts")?[path,preflight]:[path]));
assert.deepEqual(contract.graphAdditional,[...baseline.graphAdditional,"🏗️build/🕸️graph/🕰️generations/🧩️assembly/🟨️.mjs",rosterPath]);
assert.deepEqual(contract.producerAdditional,baseline.producerAdditional);
const origin=name=>pathToFileURL(join(inference,name));
const {readComponentRoster}=await import(origin("🪢️revision-graph/🟨️.mjs"));
const {producerComponentSourceFilesV1,ignoredImplementationSectionsV1}=await import(origin("♻️revision/📋️roster/🟨️.mjs"));
const {sectionalDigestV1}=await import(pathToFileURL(join(graph,"🕰️generations/🌍️environment/🟨️.mjs")));
const {default:managers}=await import(pathToFileURL(join(library,"⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs")));
const components=readComponentRoster(read(join(inference,"🗂️components/🔣️.json")));
const graphPaths=[...contract.graphSelf,...contract.graphAdditional].map(path=>resolve(library,path));
const producer=new Set([
 ...producerComponentSourceFilesV1(origin("🟨️.mjs"),components,managers.sourceFilesV1()),
 ...baseline.producerAdditional.filter(name=>!name.endsWith("taxonomy.json")).map(name=>resolve(library,name)),
]);
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const observe=(path,sectional)=>{
 const stat=lstatSync(path);assert(stat.isFile()&&stat.nlink===1);
 const bytes=readFileSync(path),ignore=sectional?ignoredImplementationSectionsV1(relative(library,path)):undefined;
 return {path:relative(root,path),digest:ignore?sectionalDigestV1(bytes.toString("utf8"),ignore):hash(bytes)};
};
const rows=[...graphPaths.map(path=>observe(path,false)),...[...producer].map(path=>observe(path,true))];
console.log(JSON.stringify({version:1,graphRows:graphPaths.length,protocol:hash(readFileSync(join(inference,"🔖️stamps/🧬️schema/🔣️.json"))),rows}));
