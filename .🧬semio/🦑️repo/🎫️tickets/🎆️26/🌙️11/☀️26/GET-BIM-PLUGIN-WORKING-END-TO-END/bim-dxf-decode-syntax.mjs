import fs from 'node:fs'; import path from 'node:path'; import assert from 'node:assert/strict'; import Parser from 'web-tree-sitter';
const ticket=import.meta.dirname, g=ticket+'/🗑️generated', rows=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-decode-mount-draft.json'));
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});
const parser=new Parser();parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
for(const row of rows.filter(r=>r.path.endsWith('.rs'))){const source=fs.readFileSync(g+'/sheet-objects/'+row.after,'utf8');assert.equal(Bun.SHA256.hash(source,'hex'),row.after);const tree=parser.parse(source);assert.equal(tree.rootNode.hasError(),false,row.path);tree.delete();}
console.log('Pinned mounted Rust sources parse.');
