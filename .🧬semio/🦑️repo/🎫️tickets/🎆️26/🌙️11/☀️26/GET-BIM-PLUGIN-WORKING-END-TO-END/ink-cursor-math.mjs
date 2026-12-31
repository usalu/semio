import assert from 'node:assert/strict';
import fs from 'node:fs';
import {Database} from 'bun:sqlite';
const v=JSON.parse(fs.readFileSync(new URL('./ink-cursor-math.json',import.meta.url),'utf8'));
const old=[];let x=v.origin;for(const w of v.columns){old.push(x);x+=w}
const cursor=v.columns.map((_,i)=>v.columns.slice(0,i).reduce((a,b)=>a+b,v.origin));
assert.deepEqual(cursor,old);
const segments=v.cloud.map((p,i)=>[p,v.cloud[(i+1)%v.cloud.length]]);
using db=new Database(':memory:');
const sql=db.query('select json_extract(value, "$[0]") x, json_extract(value, "$[1]") y from json_each(?) order by key').all(JSON.stringify(v.cloud));
assert.deepEqual(sql,v.cloud.map(([x,y])=>({x,y})));
assert.deepEqual(segments.at(-1),[v.cloud.at(-1),v.cloud[0]]);
assert.deepEqual(v.groups,['frame','schedules','captions','north','title','revisions']);
console.log(JSON.stringify({lefts:cursor,segments,groups:v.groups}));
