import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
const rows = readFileSync(process.argv[2], 'utf8').trim().split('\n').slice(1);
const db = new Database(':memory:');
const calc = db.query(`WITH input(d,w,o,l,h,extended) AS (VALUES (?1,?2,?3,?4,?5,?6)), base AS (SELECT *, 2.5*(l-h) AS maxd, d*w AS area FROM input), result AS (SELECT *, CASE WHEN extended=1 AND d<1.25*maxd THEN d ELSE min(d,maxd) END AS dayd FROM base), dims AS (SELECT *, min(o+0.5*dayd,w) AS dayw FROM result) SELECT maxd, dayd, dayw, dayd*dayw, area-dayd*dayw FROM dims`);
let count=0;
for (const row of rows) {
  const c=row.split('\t'), x=c.slice(1,6).map(Number), extended=c[6]==='true';
  const [d,w,o,l,h]=x;
  const valid=x.every(Number.isFinite) && d>0 && w>0 && o>0 && o<=w && h>=0 && l>h && Number.isFinite(d*w) && Number.isFinite(1.25*2.5*(l-h));
  if ((c[7]!=='invalid')!==valid) throw Error(c[0]+' scope');
  if(valid) {
    const result=Object.values(calc.get(...x, extended?1:0));
    for(let i=0;i<5;i++) if(Math.abs(result[i]-Number(c[7+i]))>1e-10) throw Error(c[0]+' field '+i);
  }
  count++;
}
console.log('SQLite independent fixture cases passed: '+count);
