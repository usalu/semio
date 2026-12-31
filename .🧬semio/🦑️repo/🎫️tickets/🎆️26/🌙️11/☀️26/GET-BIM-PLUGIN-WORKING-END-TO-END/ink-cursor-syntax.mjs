import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import Parser from 'web-tree-sitter';
const root=path.join(import.meta.dirname,'🗑️generated','sheet-objects');
const ids=['fb3e15af6952e474d0747dd1478cc4d1388fdc1aa1c4222b7e94143fa65a7674','dd86b252e53dd578f2485fecd248c4724d515bd90f164f3f14639b6bb7669b43'];
await Parser.init({locateFile:()=>path.join(process.cwd(),'node_modules/web-tree-sitter/tree-sitter.wasm')});
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(path.join(process.cwd(),'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
for(const id of ids){const s=fs.readFileSync(path.join(root,id),'utf8');assert.equal(Bun.SHA256.hash(s,'hex'),id);const tree=parser.parse(s);assert.equal(tree.rootNode.hasError(),false,id);tree.delete();}
console.log('Pinned ink cursor and parity test parse as Rust.');
