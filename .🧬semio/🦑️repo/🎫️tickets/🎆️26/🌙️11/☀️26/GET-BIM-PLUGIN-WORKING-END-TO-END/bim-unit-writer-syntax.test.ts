import { test, expect } from 'bun:test';
import Parser from 'web-tree-sitter';
import { readFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
const root=join(import.meta.dirname,'🗑️generated');
await Parser.init(); const parser=new Parser(); parser.setLanguage(await Parser.Language.load(resolve('node_modules','tree-sitter-wasms','out','tree-sitter-rust.wasm')));
test('unit writer source and Rust tests parse against pinned preimages',()=>{
const rows=JSON.parse(readFileSync(join(root,'bim-unit-writer-stage-v3.json'),'utf8')).changes;
for(const row of rows.filter((row:{path:string})=>row.path.endsWith('.rs'))){
const before=readFileSync(join(root,'am','04','objects',row.before)); const after=readFileSync(join(root,'sheet-objects',row.after));
expect(Bun.SHA256.hash(before,'hex')).toBe(row.before);expect(Bun.SHA256.hash(after,'hex')).toBe(row.after);
const a=parser.parse(before.toString())!,b=parser.parse(after.toString())!;expect(b.rootNode.hasError(),row.path).toBe(a.rootNode.hasError());expect(b.rootNode.hasError(),row.path).toBe(false);a.delete();b.delete();}
});
