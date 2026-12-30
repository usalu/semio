import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
export class Cache {
 constructor(limit){this.limit=limit;this.used=0;this.map=new Map()}
 hit(key,positions,x){let row=this.map.get(key);if(row){this.map.delete(key);this.map.set(key,row)}else{row={values:[],bytes:Buffer.byteLength(key)+positions.length*8};if(row.bytes<=this.limit){while(this.used+row.bytes>this.limit){let [k,v]=this.map.entries().next().value;this.map.delete(k);this.used-=v.bytes}this.map.set(key,row);this.used+=row.bytes}}let count=0;const at=i=>{if(i in row.values)return row.values[i];count++;return row.values[i]=positions[i]};let left=at(0);for(let i=1;i<positions.length;i++){let right=at(i);if(x<(left+right)/2)return {byte:i-1,count};left=right}return {byte:positions.length-1,count}}
}
const rows=JSON.parse(readFileSync(new URL('./mg-hit-cache-cases.json',import.meta.url)));for(const row of rows){let c=new Cache(1024),a=c.hit(row.id,row.positions,row.x),b=c.hit(row.id,row.positions,row.x);assert.equal(a.byte,row.expected,row.id);assert.equal(b.byte,row.expected,row.id);assert.equal(b.count,0)}let c=new Cache(20);c.hit('12345',[0,1,2],4);assert.equal(c.used,0);console.log('prototype fixture passed');
