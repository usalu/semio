/** 🧭️ Independently evaluate table pointer TSV cases using SQLite interval joins. */
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {Database} from 'bun:sqlite';
const base='🧰️framework/🔨️modules/🖱️ui';
const fixture=await readFile(`${base}/🎯️targets/🧊️wgpu/⚡️events/table-pointer.tsv`,'utf8');
const contract=await readFile(`${base}/🧬️contract/📊️table-cell-pick/🦀️.rs`,'utf8');
const width=Number(contract.match(/pub const TABLE_COLUMN_WIDTH_PX:\s*f32\s*=\s*([0-9.]+)\s*;/u)?.[1]);
assert.equal(width,192,'Expected the current contract track width');
const db=new Database(':memory:');
const hit=db.query(`WITH RECURSIVE tracks(n) AS (SELECT 0 WHERE ?4 > 0 UNION ALL SELECT n+1 FROM tracks WHERE n+1 < ?4)
SELECT n FROM tracks WHERE typeof(?1) IN ('integer','real') AND typeof(?2) IN ('integer','real') AND typeof(?3) IN ('integer','real') AND ?2 > 0 AND ?3 >= ?1 AND ?3 < ?1+?2 AND CASE WHEN ?5 = 0 THEN ?3 >= ?1+n*?6 AND ?3 < ?1+(n+1)*?6 ELSE ?3 >= ?1+?2-(n+1)*?6 AND ?3 < ?1+?2-n*?6 END ORDER BY n LIMIT 1`);
const outcomes=[];
for(const line of fixture.trim().split(/\r?\n/u)){
  const fields=line.split('\t');assert.equal(fields.length,7,'Invalid TSV row');
  const [id,l,w,x,count,rtl,expected]=fields;
  assert.ok(id && /^(true|false)$/u.test(rtl!));
  const [left,extent,pointer,columns]=[l,w,x,count].map(Number);
  assert.ok([left,extent,pointer,columns].every(Number.isFinite) && Number.isInteger(columns));
  const row=hit.get(left!,extent!,pointer!,columns!,rtl==='true'?1:0,width) as {n:number}|null;
  const actual=row?.n??null, wanted=expected==='-'?null:Number(expected);
  assert.equal(actual,wanted,id);outcomes.push({id,actual});
}
assert.equal(hit.get(0,100,Number.NaN,1,0,width),null,'SQLite NULL/NaN is outside all finite tracks');
assert.equal(hit.get(0,0,0,1,0,width),null,'Zero extent cannot contain a hit');
db.close();console.log(JSON.stringify({fixtureRows:outcomes.length,outcomes,extra:['NaN','zero-width'],oracle:'SQLite interval join'}));
