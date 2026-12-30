import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./dwg-spline-record-cases.json" with {type:"json"};
test("independent spline frame bounds and SQLite CRC",()=>{
 const sql=new Database(":memory:");
 const crc=sql.query(`WITH RECURSIVE step(i,bit,c) AS (SELECT 0,0,49345 UNION ALL SELECT CASE WHEN bit=9 THEN i+1 ELSE i END, CASE WHEN bit=9 THEN 0 ELSE bit+1 END, CASE WHEN bit=0 THEN (c | json_extract(?1,'$['||i||']')) - (c & json_extract(?1,'$['||i||']')) WHEN bit=9 THEN c WHEN (c & 1)=0 THEN c >> 1 ELSE ((c >> 1) | 40961) - ((c >> 1) & 40961) END FROM step WHERE i < json_array_length(?1)) SELECT c FROM step WHERE i=json_array_length(?1) AND bit=0`);
 for(const row of fixture.cases){
  const bytes=row.bytes, payload=bytes.slice(3,-2), stored=bytes.at(-2)!+256*bytes.at(-1)!;
  expect(bytes[0]+256*bytes[1]).toBe(payload.length);
  expect((crc.get(JSON.stringify(bytes.slice(0,-2))) as any).c).toBe(stored);
  const bits=payload.flatMap(x=>Array.from({length:8},(_,n)=>(x>>(7-n))&1));
  let at=0; const take=(n:number)=>{let x=0;for(let i=0;i<n;i++)x=x*2+bits[at++];return x};
  const bs=()=>{const k=take(2);return k===2?0:k===3?256:k===1?take(8):take(8)+256*take(8)};
  const bl=()=>{const k=take(2);return k===2?0:k===1?take(8):take(8)+256*take(8)+65536*take(8)+16777216*take(8)};
  expect([take(2),take(8),take(8),take(8),bs()]).toEqual([0,36,1,33,0]);
  expect([take(1),take(2),bl(),take(1),bs(),take(2),take(2),take(2),take(2),take(8),take(3),bs(),take(8)]).toEqual([0,2,0,1,256,1,0,0,0,0,0,0,29]);
  expect([bl(),bl(),take(3),take(2),take(2),bl(),bl(),take(1)]).toEqual([1,3,0,2,2,2,row.truncated && !row.short?1000:1,Number(row.weighted)]);
  expect(at).toBe(row.position); expect(row.mainEnd-at).toBe(row.truncated && !row.short?0:(row.weighted?12:10)-(row.short?1:0));
  expect(payload.length*8-bytes[2]-1).toBe(row.mainEnd);
 }
});
