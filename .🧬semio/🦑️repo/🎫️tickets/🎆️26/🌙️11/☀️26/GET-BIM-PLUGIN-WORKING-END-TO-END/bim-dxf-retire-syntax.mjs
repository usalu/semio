import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import Parser from 'web-tree-sitter';
const ticket=import.meta.dirname,g=ticket+'/🗑️generated';
const rows=JSON.parse(fs.readFileSync(ticket+'/bim-dxf-retire-draft.json','utf8'));
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
for(const row of rows.filter(r=>r.path.endsWith('.rs'))){
 const source=fs.readFileSync(g+'/sheet-objects/'+row.after,'utf8');
 assert.equal(Bun.SHA256.hash(source,'hex'),row.after);
 const tree=parser.parse(source);assert.equal(tree.rootNode.hasError(),false,row.path);tree.delete();
}
const source=fs.readFileSync(g+'/sheet-objects/'+rows[0].after,'utf8');
for(const kind of ['Path','Insert','Text','Section'])assert.match(source,new RegExp('#\\[derive\\([^\\n]*semio_framework_value::RetireOwned[^\\n]*\\)\\]\\npub (?:struct|enum) '+kind+'\\b'));
const manifest=fs.readFileSync(g+'/sheet-objects/'+rows[1].after,'utf8');
const cargo=rows[1].path;
for(const m of manifest.matchAll(/semio-framework-value(?:-clone-source-testing|-testing-allocator)? = \\{ path = "([^"]+)" \\}/g)){
 const target=path.resolve(process.cwd(),path.dirname(cargo),m[1],'Cargo.toml');
 assert.ok(fs.existsSync(target),target);
}
console.log('Pinned Rust source parses and retirement dependency paths exist');
