import {test,expect} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {Database} from 'bun:sqlite';
import Parser from 'web-tree-sitter';
import {join} from 'node:path';
import vectors from './bim-outline-pointer-merge.vectors.json';
const root=process.cwd(),ticket=import.meta.dir;
const live=join(root,'✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient/🦀️.rs');
const candidate=join(ticket,'🗑️generated/outline-cursor-objects/9ec2e9f6f017b42056ff12f7ba0aaaa69d6fc24136addc71fd88f94663e2c81e');
const output=join(ticket,'🗑️generated/outline-pointer-objects');
const after=async()=>{const review=JSON.parse(await readFile(join(ticket,'bim-outline-pointer-merge-review.json'),'utf8'));return await readFile(join(output,review.changes[0].after),'utf8')};
test('page and pointer reordering follows independently selected generation lanes',()=>{
 using db=new Database(':memory:');
 for(const c of vectors.cases){db.run('create temp table writes (kind text,pointer integer,outline integer,off integer,probe text,surface integer)');for(const kind of c.order){const x=c[kind as 'page'|'pointer'];db.run('insert into writes values (?,?,?,?,?,?)',[kind,x.pointerGeneration,x.outlineGeneration,x.outlineOffset,x.probe,Number(x.surface)]);}const row=db.query('select (select pointer from writes order by pointer desc limit 1) pointerGeneration, (select outline from writes order by outline desc limit 1) outlineGeneration, (select off from writes order by outline desc limit 1) outlineOffset, (select probe from writes order by pointer desc limit 1) probe, (select surface from writes order by pointer desc limit 1) surface').get() as any;expect({...row,surface:!!row.surface}).toEqual(c.expected);db.run('drop table writes');}
});
test('live and candidate preserve each owned pointer field when a stale page lands',async()=>{
 const s=await readFile(live,'utf8');expect(s).toContain('self.preview.surface != before.preview.surface');expect(s).toContain('self.preview.surface = base.preview.surface;');
 const staged=await after();expect(staged).toContain('self.preview.probe.clone_from(&base.preview.probe);');
 expect((await readFile(candidate,'utf8'))).toContain('self.preview.probe != before.preview.probe');
});

test('follow-up pins the selected cursor postimages and parses exact Rust',async()=>{
 const review=JSON.parse(await readFile(join(ticket,'bim-outline-pointer-merge-review.json'),'utf8'));
 const parent=JSON.parse(await readFile(join(ticket,'bim-plan-outline-release-review.json'),'utf8'));
 await Parser.init({locateFile:()=>join(root,'node_modules/web-tree-sitter/tree-sitter.wasm')});
 const parser=new Parser();parser.setLanguage(await Parser.Language.load(join(root,'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
 for(const row of review.changes){const source=await readFile(join(output,row.after));expect(Bun.SHA256.hash(source,'hex')).toBe(row.after);expect(parent.changes.find((item:any)=>item.path===row.path)?.after??null).toBe(row.before);if(row.path.endsWith('.rs'))expect(parser.parse(source.toString()).rootNode.hasError()).toBe(false);}
 expect(parser.parse(await readFile(live,'utf8')).rootNode.hasError()).toBe(false);
 expect(JSON.parse((await readFile(join(output,review.changes[2].after))).toString())).toEqual(vectors);
});
