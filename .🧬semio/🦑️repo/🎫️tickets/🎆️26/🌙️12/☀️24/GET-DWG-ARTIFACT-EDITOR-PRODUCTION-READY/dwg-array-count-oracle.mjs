import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
const {cases,rectangular:r}=JSON.parse(await readFile(new URL('./dwg-array-count-fixture.json',import.meta.url),'utf8'));
function count(value){
  if(typeof value!=='number' && (typeof value!=='string' || value.trim()==='')) return {error:'input'};
  const n=Number(value);
  if(!Number.isFinite(n)) return {error:'input'};
  if(!Number.isInteger(n) || n<1 || n>4294967295) return {error:'range'};
  return {expected:n};
}
for(const c of cases) assert.deepEqual(count(c.input),c.error?{error:c.error}:{expected:c.expected},JSON.stringify(c));
const points=Array.from({length:r.rows*r.columns},(_,i)=>[(i%r.columns)*r.columnSpacing,Math.floor(i/r.columns)*r.rowSpacing]);
assert.deepEqual(points,r.expected);
console.log('array count fixture: '+cases.length+' boundaries and rectangular positions passed');
