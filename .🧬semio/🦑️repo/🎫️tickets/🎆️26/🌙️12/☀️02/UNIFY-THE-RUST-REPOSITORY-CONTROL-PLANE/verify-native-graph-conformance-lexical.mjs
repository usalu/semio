/** 🧬️ Compares native lexical observations with the actual retained conformance implementation. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [root,generated,native]=process.argv.slice(2);
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const base=join(library,"🏗️build/🕸️graph/📥️inference/🔖️stamps/🧮️conformance");
const {CONFORMANCE_SOURCE_POLICY_V1,CONFORMANCE_CORPUS_V1,closureFilesV1,directImportsV1}=await import(pathToFileURL(join(base,"🟨️.mjs")));
const actual=[...new Set(Object.values(CONFORMANCE_CORPUS_V1.providers).flatMap(provider=>closureFilesV1(provider.entries,library)))].filter(path=>!path.endsWith(".json")).map(path=>resolve(library,path));
const fixture=mkdtempSync(join(generated,"graph-lex-"));
const prefixes=["","\n","(",";","A","$","猫","\uFEFF","\u0085","\u00A0","\u2028","}","_","é","."];
const bodies=['import X from "./same.ts"', 'export X from "./same.ts"', 'import "./effect.ts"', 'import ("./dynamic.ts")', 'require ("./require.mjs")',
 'import fromElse from"./second-path.ts"', 'IMPORT "./case.ts"', 'import("unsure\' )', 'import(\'\')',
 'export {x}\nfrom\u2028"./z.mjs"', 'const x = "import y from \'.\'"', "import x `load` from './literal.js'", 'require("a", "b")'];
try{
 const cases=[];
 for(const a of prefixes)for(const b of bodies)cases.push(a+b);
 let state=43;
 const pick=values=>values[(state=(Math.imul(state,1664525)+1013904223)>>>0)%values.length];
 for(let i=0;i<384;i++)cases.push(Array.from({length:8},()=>pick(prefixes)+pick(bodies)).join(pick(["","\n"," ","\\",";"])));
 cases.push('require("😀")\nrequire("〆")\nrequire("a")', 'foorequire("x") $require("y")', 'import(\'./multi\nline.ts\")');
 const authored=cases.map((text,index)=>{const path=join(fixture,index+".ts");writeFileSync(path,text);return path;});
 const paths=[...actual,...authored],expected=paths.map(path=>directImportsV1(readFileSync(path,"utf8")).map(value=>Buffer.from(value).toString("hex")));
 const started=performance.now();
 const result=spawnSync(native,[String(CONFORMANCE_SOURCE_POLICY_V1.minimumLexicalWork),String(CONFORMANCE_SOURCE_POLICY_V1.maximumWorkPerSourceByte)],{input:paths.join("\n")+"\n",encoding:"utf8",timeout:40000,maxBuffer:4*1024*1024});
 const nativeMs=performance.now()-started;
 assert.equal(result.status,0,result.stderr);
 const nativeRows=result.stdout.trimEnd().split("\n");
 while(nativeRows.length<paths.length)nativeRows.push("");
 for(const [index,row] of nativeRows.entries())assert.deepEqual(row===""?[]:row.slice(0,-1).split(","),expected[index],paths[index]+(index>=actual.length?" "+JSON.stringify(cases[index-actual.length]):""));
 console.log(JSON.stringify({version:1,physical:actual.length,synthetic:authored.length,nativeMs}));
}finally{rmSync(fixture,{recursive:true});}
