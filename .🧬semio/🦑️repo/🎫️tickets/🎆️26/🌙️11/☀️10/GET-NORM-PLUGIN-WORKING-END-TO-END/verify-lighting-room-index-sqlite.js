import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
const rows=readFileSync(process.argv[2],'utf8').trim().split('\n').slice(1);
const db=new Database(':memory:');
const query=db.query('SELECT (1.0 * ?1 * ?2) / ((?3 - ?4) * (?1 + ?2)) AS room_index');
let count=0;
for (const row of rows) {
  const c=row.split('\t'), x=c.slice(1,5).map(Number), [a,b,l,h]=x;
  const area=a*b, denominator=(l-h)*(a+b);
  const valid=x.every(Number.isFinite) && a>0 && b>0 && h>=0 && l>h && Number.isFinite(area) && area>0 && Number.isFinite(denominator) && denominator>0 && Number.isFinite(area/denominator) && area/denominator>0;
  if ((c[5]!=='invalid')!==valid) throw Error(c[0]+' scope');
  if(valid && Math.abs(query.get(...x).room_index-Number(c[5]))>1e-12) throw Error(c[0]+' value');
  count++;
}
console.log('SQLite independent fixture cases passed: '+count);
