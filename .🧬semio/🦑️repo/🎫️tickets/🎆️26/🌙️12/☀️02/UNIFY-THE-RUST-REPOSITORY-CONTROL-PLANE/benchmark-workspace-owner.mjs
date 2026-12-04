import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import ts from "typescript";
const relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧶️bun-lock/🟨️.mjs";
const lock=ts.parseConfigFileTextToJson("bun.lock",readFileSync("bun.lock","utf8")).config;
const patches=Object.fromEntries(Object.values(lock.patchedDependencies??{}).map(path=>[path,readFileSync(path)]));
const graphs=await Promise.all(process.argv.slice(2).map(async root=>(await import(pathToFileURL(join(root,relative)).href)).bunLockGraph(lock,patches)));
const inputs=Array.from(graphs[0].workspacePackages.values(),path=>path+"/src/commands/index.ts");
const names=["typescript","ajv","bun:test","@modelcontextprotocol/sdk","unknown-project-input"];
const samples=graphs.map(()=>[]);let expected;
for(let i=0;i<9;i++){
 for(const j of i%2?[1,0]:[0,1]){
  const started=performance.now(),answers=[];
  for(const file of inputs)for(const name of names)answers.push(graphs[j].resolveImport(file,name));
  samples[j].push(performance.now()-started);
  if(!expected)expected=answers;else assert.deepEqual(answers,expected);
 }
}
console.log(JSON.stringify({workspaceRoots:inputs.length,queries:inputs.length*names.length,medianMs:samples.map(times=>times.sort((a,b)=>a-b)[4])}));
