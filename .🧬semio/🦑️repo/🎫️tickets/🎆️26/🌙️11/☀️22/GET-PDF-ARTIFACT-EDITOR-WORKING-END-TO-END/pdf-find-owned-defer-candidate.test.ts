import {test,expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFileSync} from 'node:fs';
import {mayContinue} from './pdf-find-owned-defer-candidate.ts';
const vectors=JSON.parse(readFileSync(new URL('./pdf-find-owned-defer-vectors.json',import.meta.url),'utf8'));
test('captured Find owner must match the full live lifetime before scanning',()=>{
 const db=new Database(':memory:');db.exec('create table owner(controller text,instance text,mount text,document text,window text,windowLife text,generation text,revision text,visible integer)');
 const keys=['controller','instance','mount','document','window','windowLife','generation','revision','visible'];
 const values=(o:any)=>keys.map(k=>k==='visible'?Number(o[k]):o[k]);
 db.query('insert into owner values(?,?,?,?,?,?,?,?,?)').run(...values(vectors.owner));
 const oracle=db.query('select count(*) as n from owner where controller=? and instance=? and mount=? and document=? and window=? and windowLife=? and generation=? and revision=? and visible=?');
 for(const row of vectors.cases){let scans=0;if(mayContinue(vectors.owner,row.current))scans++;expect(scans,row.name).toBe(Number(row.expected));expect((oracle.get(...values(row.current)) as {n:number}).n,row.name).toBe(Number(row.expected));}
 expect(mayContinue(null,vectors.owner)).toBe(false);
 for(const generation of ['0','03','18446744073709551616']){
  const malformed={...vectors.owner,generation};expect(mayContinue(malformed,malformed)).toBe(false);
 }
 db.close();
});
