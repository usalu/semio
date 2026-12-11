import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import assert from "node:assert/strict";
const root=process.cwd(),dir=import.meta.dir,fixture=JSON.parse(readFileSync(resolve(dir,"warden-budget-sources-fixture.json"),"utf8"));
const bytes=(name:string)=>readFileSync(resolve(root,name)),sha=(data:Uint8Array|string)=>createHash("sha256").update(data).digest("hex");
const original=bytes(fixture.sourceSchema).toString("utf8");assert.equal(sha(original),fixture.baselineSha256);
const anchor="    "+fixture.anchor+",\n",insert=fixture.paths.map((path:string)=>"    "+JSON.stringify(path)+",\n").join("");assert.equal(original.split(anchor).length,2);
const candidate=original.replace(anchor,anchor+insert);assert.equal(sha(candidate),fixture.candidateSha256);assert.equal(sha(readFileSync(resolve(dir,"warden-budget-sources-candidate.patch"))),fixture.patchSha256);
const old=JSON.parse(original).definitions.Sources.const as string[],sources=JSON.parse(candidate).definitions.Sources.const as string[];assert.equal(new Set(sources).size,sources.length);
for(const path of fixture.paths){assert.equal(old.includes(path),false);assert.equal(sources.filter(x=>x===path).length,1);const absolute=resolve(root,fixture.base,path),relative=absolute.slice(root.length+1);assert.equal(sha(bytes(relative)),fixture.eachFileSha256[relative]);}
const digest=(changed?:string)=>{const h=createHash("sha256");for(const path of sources){const absolute=resolve(root,fixture.base,path);let input=absolute===resolve(root,fixture.sourceSchema)?Buffer.from(candidate):readFileSync(absolute);if(path===changed)input=Buffer.concat([input,Buffer.from("fixture-change")]);h.update(input);}return h.digest("hex").slice(0,16);};
const baseline=digest();for(const path of fixture.paths)assert.notEqual(digest(path),baseline,path);
console.log(JSON.stringify({candidateSha256:sha(candidate),trackedNewFiles:fixture.paths.length,changedFilesTriggerDigest:fixture.paths.length,candidateDigest:baseline}));
