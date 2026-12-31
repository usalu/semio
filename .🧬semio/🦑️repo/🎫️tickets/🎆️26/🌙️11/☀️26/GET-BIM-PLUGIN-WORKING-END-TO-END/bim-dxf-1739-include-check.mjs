import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import Parser from 'web-tree-sitter';import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const t=import.meta.dirname,g=t+'/🗑️generated',root='/Users/ueli/.l/3f08/c/11ee309f406c/',review=fs.readFileSync(t+'/bim-dxf-cargo-layer-review-1739.json');
assert.equal(Bun.SHA256.hash(review,'hex'),'38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c');
const rows=JSON.parse(review).changes,parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
for(const row of JSON.parse(fs.readFileSync(g+'/sheet-draft-1625.json')).changes)parents.set(row.path,{row,dir:g+'/sheet'});
for(const row of rows){let data=fs.readFileSync(g+'/sheet-objects/'+row.after);assert.equal(Bun.SHA256.hash(data,'hex'),row.after);parents.set(row.path,{row,dir:g+'/sheet'});}
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
const missing=[];
for(const row of rows.filter(r=>r.path.endsWith('.rs'))){let source=fs.readFileSync(g+'/sheet-objects/'+row.after,'utf8'),tree=parser.parse(source);assert.equal(tree.rootNode.hasError(),false,row.path);
for(const m of source.matchAll(/include_(?:str|bytes)!\s*\(\s*"([^"]+)"\s*\)/g)){const rel=path.normalize(path.join(path.dirname(row.path),m[1])),found=parents.has(rel)||fs.existsSync(root+rel);console.log(found?'FOUND':'MISSING',rel);if(!found)missing.push(rel)}tree.delete();}
console.log('missing count:',missing.length);if(missing.length)process.exitCode=1;
