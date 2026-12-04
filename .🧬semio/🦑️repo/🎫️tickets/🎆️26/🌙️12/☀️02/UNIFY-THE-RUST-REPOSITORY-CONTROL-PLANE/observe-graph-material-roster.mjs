/** 🗂️ Observes the retained graph source ordering before replacing the inline declarations. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [root,witness]=process.argv.slice(2);
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const graph=join(library,"🏗️build/🕸️graph"),inference=join(graph,"📥️inference");
const authority=join(graph,"🔐️authority/🟦️.ts"),read=name=>readFileSync(name,"utf8");
const scoped=(module,path)=>relative(library,resolve(dirname(module),path));
const code=read(authority);
const own=code.split("\n").find(line=>line.startsWith("export const graphSelfUrlsV1="));
const extra=code.split("\n").find(line=>line.startsWith("const graphImplementationUrlsV1="));
assert(own&&extra);
const split=own.split("...")[1];
const graphSelf=[...[...own.split("...")[0].matchAll(/"(\.\.\/[^"]+)"/gu)].map(row=>scoped(authority,row[1])),
 ...[...split.slice(0,split.indexOf("].map")).matchAll(/"([^"]+)"/gu)].map(row=>scoped(authority,"../"+row[1]+"/🟦️.ts"))];
const snapshot=read(join(graph,"📏️policy/🟦️.ts")).match(/graphSnapshotPolicyUrlV1=\(\)=>new URL\("([^"]+)"/u)[1];
const graphAdditional=[...extra.matchAll(/new URL\("([^"]+)"|graphSnapshotPolicyUrlV1\(\)/gu)].map(row=>row[1]===undefined?scoped(join(graph,"📏️policy/🟦️.ts"),snapshot):scoped(authority,row[1]));
const {implementationAuthorityFilesV1}=await import(pathToFileURL(join(inference,"♻️revision/📋️roster/🟨️.mjs")));
const coordinates=await import(pathToFileURL(join(inference,"📍️coordinates/📋️paths/🟨️.mjs")));
const producerAdditional=implementationAuthorityFilesV1(coordinates);
const observed=witness?JSON.parse(read(witness)):undefined;
const workspace=paths=>paths.map(path=>relative(root,resolve(library,path)));
if(observed)assert.deepEqual(workspace([...graphSelf,...graphAdditional]),observed.raw.slice(0,observed.roster.graph).map(row=>row.path));
const canonical=(path)=>createHash("sha256").update(readFileSync(resolve(library,path))).digest("hex");
console.log(JSON.stringify({version:1,graphSelf,graphAdditional,producerAdditional,graphDigests:[...graphSelf,...graphAdditional].map(canonical)},null,2));
