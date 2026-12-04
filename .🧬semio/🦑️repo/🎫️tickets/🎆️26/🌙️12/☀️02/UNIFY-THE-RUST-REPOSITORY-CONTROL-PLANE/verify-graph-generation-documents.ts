import {strict as assert} from "node:assert";
import {spawnSync} from "node:child_process";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import corpus from "./graph-generation-document-corpus.json";
import material from "./graph-sealed-head-material.json";
const {readGenerationManifestV1,readGenerationPointerV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/🟨️.mjs")).href);
const base={manifest:JSON.parse(Buffer.from(material.manifest,"base64").toString()),pointer:JSON.parse(Buffer.from(material.pointer,"base64").toString())};
const oracle=spawnSync("repo",["tools","exec","--light","python","--",join(import.meta.dir,"verify-graph-generation-document-oracle.py"),join(import.meta.dir,"graph-generation-document-corpus.json"),join(import.meta.dir,"graph-sealed-head-material.json")],{encoding:"utf8",maxBuffer:1048576});assert.equal(oracle.status,0,oracle.stderr);const expected=JSON.parse(oracle.stdout);
for(const [index,c] of corpus.cases.entries()){const d=structuredClone((base as any)[c.scope]);if("renameOwner" in c){d.owners[c.renameOwner]=d.owners.p0;delete d.owners.p0;}for(const {path,value} of c.sets){let node=d;for(const part of path.slice(0,-1))node=node[part];node[path.at(-1)!]=value;}let accept=false;try{(c.scope==="manifest"?readGenerationManifestV1:readGenerationPointerV1)(Buffer.from(JSON.stringify(d)));accept=true;}catch{}assert.equal(accept,c.expected,c.id);assert.deepEqual({id:c.id,accept},expected[index]);}
console.log(JSON.stringify({version:1,cases:corpus.cases.length,retained:true,independentPython:true}));
