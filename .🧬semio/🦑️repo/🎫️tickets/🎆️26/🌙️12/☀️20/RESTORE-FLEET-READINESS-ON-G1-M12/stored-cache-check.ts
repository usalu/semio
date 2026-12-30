/** 🧪 Exercise the pinned real diagnostic function with a ticket-only policy candidate. */
import {strict as assert} from 'node:assert';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {Database} from 'bun:sqlite';

const root=join(process.cwd(),'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed');
const read=(path:string,sha:string)=>{const bytes=readFileSync(path);assert.equal(createHash('sha256').update(bytes).digest('hex'),sha);return bytes.toString();};
const source=read(join(root,'🚦️trampoline/🟦️.ts'),'659f01e63afdc528669c9b4cfb9eeae82cd4e832b4bd5e107820c999a65ed75a');
const recovery=JSON.parse(read(join(root,'🚦️trampoline/🧬️recovery.json'),'9bc89e07b51e6c253e854fa853b2b202b23296dceddb5a0c0955e359be34800c'));
const policy=JSON.parse(read(join(root,'🔣️.json'),'5951686968f5ef3eec076f90490092c7f72d6205e45f78238a9f204880a4d4bf'));
const start=source.indexOf('export function diagnosticStoredOnlyV1('),end=source.indexOf('\n}',start)+2;assert(start>=0&&end>start);
const actual=source.slice(start,end);
async function load(data:unknown){
 const text=`const recoveryV1=${JSON.stringify(data)}; const sealedStageCommandV1=(environment)=>environment[${JSON.stringify(policy.promotion.stage.environment)}]===${JSON.stringify(policy.promotion.stage.value)}; ${actual}`;
 const js=new Bun.Transpiler({loader:'ts',target:'bun'}).transformSync(text);
 return (await import(`data:text/javascript;base64,${Buffer.from(js).toString('base64')}`)).diagnosticStoredOnlyV1;
}
const before=await load(recovery);assert.equal(before(['repo','cache','status','--json'],'sealed',{}),false);
const next={...recovery,commands:[...recovery.commands,['cache','status']]};const candidate=await load(next);
const cases=JSON.parse(readFileSync(join(import.meta.dir,'stored-cache-cases.json'),'utf8')).cases;
const db=new Database(':memory:');
try{
 const q=db.query("SELECT ?1='sealed' AND ((?2='fleet' AND ?3 IN ('status','why-not-ready')) OR (?2='tools' AND ?3='exec' AND ?4=1) OR (?5=0 AND ((?2='tools' AND ?3 IN ('setup','verify')) OR ?2='doctor' OR (?2='cache' AND ?3='status')))) AS v");
 for(const row of cases){const pre=row.argv.slice(0,row.argv.indexOf('--')<0?undefined:row.argv.indexOf('--'));let words=pre.filter((x:string)=>!x.startsWith('--'));if(words[0]==='repo')words=words.slice(1);
  const modeled=Boolean((q.get(row.mode,words[0]??'',words[1]??'',Number(pre.includes('--light')),Number(row.ready)) as {v:number}).v);
  assert.equal(modeled,row.stored,row.name);assert.equal(candidate(row.argv,row.mode,row.ready?{SEMIO_READY_STAGE:'1'}:{}),row.stored,row.name);
 }
}finally{db.close();}
assert(!policy.promotion.current.some((row:string[])=>row[0]==='cache'&&row[1]==='status'));
console.log(`${cases.length} pinned-function cases and independent SQLite model passed; no trampoline or cache-status was run`);
