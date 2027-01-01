import {test,expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import Parser from 'web-tree-sitter';
import vectors from './bim-window-retirement-seam.vectors.json';
const root=process.cwd(),ticket=import.meta.dir,objects=join(ticket,'🗑️generated/window-retirement-objects');
test('retirement delivery is once per event and waits for owner readiness',()=>{
 for(const row of vectors.cases){let delivered=false,calls=0;for(const step of row.steps){if(step==='reset')delivered=false;else if(step==='ready'&&!delivered){calls++;delivered=true;}}using db=new Database(':memory:');const r=db.query("with recursive s(i,delivered,calls) as (select 0,0,0 union all select i+1, case json_extract(?1,'$['||i||']') when 'reset' then 0 when 'ready' then 1 else delivered end, calls+case when json_extract(?1,'$['||i||']')='ready' and delivered=0 then 1 else 0 end from s where i<json_array_length(?1)) select calls from s order by i desc limit 1").get(JSON.stringify(row.steps)) as {calls:number};expect(calls).toBe(row.retireCalls);expect(calls).toBe(r.calls);}
});
test('exact staged seam includes single-delivery state and parses',async()=>{
 const review=JSON.parse(await readFile(join(ticket,'bim-window-retirement-seam-review.json'),'utf8'));
 expect(review.changes).toHaveLength(3);
 await Parser.init({locateFile:()=>join(root,'node_modules/web-tree-sitter/tree-sitter.wasm')});const parser=new Parser();parser.setLanguage(await Parser.Language.load(join(root,'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
 for(const row of review.changes){const source=await readFile(join(objects,row.after));expect(Bun.SHA256.hash(source,'hex')).toBe(row.after);expect(parser.parse(source.toString()).rootNode.hasError()).toBe(false);}
 const host=(await readFile(join(objects,review.changes[2].after),'utf8'));expect(host).toContain('!self.host_events.action_window_retired');expect(host).toContain('self.host_events.action_window_retired = true');expect(host).toContain('self.host_events.action_window_retired = false');
});
