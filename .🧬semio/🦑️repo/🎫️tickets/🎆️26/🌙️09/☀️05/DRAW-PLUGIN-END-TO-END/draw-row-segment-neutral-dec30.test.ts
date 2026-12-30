import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";

test("row cuts preserve JSON and fit the legacy segment bound",async()=>{
 const fixture=JSON.parse(await readFile(new URL("./draw-row-segment-neutral-dec30.json",import.meta.url),"utf8"));const rows=fixture.rows.map((row:unknown)=>JSON.stringify(row));
 const lane=Buffer.from("["+rows.join(",")+"]"),max=fixture.max,min=max-3,limit=Math.ceil(lane.length/max);let position=1;const boundaries:number[]=[];
 for(const row of rows.slice(0,-1)){position+=Buffer.byteLength(row);boundaries.push(position);position++;}
 using db=new Database(":memory:");const can=db.query("select (?1+1+cast((?2+?3-1)/?3 as integer))<=?4 as admitted");let emitted=0,start=0;const segments:Buffer[]=[];
 for(const boundary of boundaries){while(boundary-start>min){let end=start+min;while(end<lane.length&&(lane[end]!&0xc0)===0x80)end++;segments.push(lane.subarray(start,end));start=end;emitted++;}
  const result=can.get(emitted,lane.length-boundary,min,limit) as {admitted:number};if(result.admitted&&boundary>start){segments.push(lane.subarray(start,boundary));start=boundary;emitted++;}}
 while(start<lane.length){let end=Math.min(start+min,lane.length);while(end<lane.length&&(lane[end]!&0xc0)===0x80)end++;segments.push(lane.subarray(start,end));start=end;}
 expect(Buffer.concat(segments).equals(lane)).toBe(true);expect(JSON.parse(Buffer.concat(segments).toString())).toEqual(fixture.rows);expect(segments.every(part=>part.length<=max)).toBe(true);
 const fixed:number[]=[];for(let start=0;start<lane.length;){let end=Math.min(start+min,lane.length);while(end<lane.length&&(lane[end]!&0xc0)===0x80)end++;fixed.push(end-start);start=end;}expect(segments.length).toBeLessThanOrEqual(fixed.length);
});
