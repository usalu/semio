import {plugin} from "bun";
import {existsSync,mkdtempSync,mkdirSync,readFileSync,rmSync} from "node:fs";
import {resolve,dirname,join} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import assert from "node:assert/strict";
const ticket=dirname(fileURLToPath(import.meta.url)),root=process.cwd(),tree=resolve(ticket,"🗑️generated/locale/tree");
const rel="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/";
plugin({name:"stage-fallback",setup(build){build.onResolve({filter:/^\.{1,2}\//},args=>{if(!args.importer.startsWith(tree+"/"))return;const target=resolve(dirname(args.importer),args.path);if(existsSync(target))return {path:target};return {path:resolve(root,target.slice(tree.length+1))};});}});
const {landLiveGapsV1}=await import(pathToFileURL(resolve(tree,rel,"🩺️live-gaps/🟦️.ts")).href);
const policy=JSON.parse(readFileSync(resolve(root,rel,"🩺️live-gaps/🔣️.json"),"utf8"));
const fixture=JSON.parse(readFileSync(resolve(tree,rel,"🧪️tests/🩺️live-gaps/🔣️.json"),"utf8"));
const tmp=mkdtempSync(resolve(ticket,"🗑️generated/locale-proof-"));
try {
 mkdirSync(join(tmp,"🧰️framework/🛍️products/🦑️repo"),{recursive:true});
 for(const row of fixture.success){
  const said=[];
  const changeset={stage:{version:1,id:"proof",lane:"locale",title:"proof",bases:{},deletes:[]},entries:[],bytes:new Map()};
  const open=await landLiveGapsV1({root:tmp,changeset,environment:{},language:row.language,notice:line=>said.push(line)},{tool:async()=>({findings:[]}),now:()=>0,rules:{...policy,imports:{...fixture.rules,roots:[],beside:{...fixture.rules.beside,roots:[]}},manifests:{roots:[]}}});
  assert.deepEqual(open,[]);
  assert.deepEqual(said.sort(),[...row.lines].sort());
 }
 console.log("staged landLiveGapsV1: six success messages pass in en/de");
} finally {rmSync(tmp,{recursive:true,force:true});}
