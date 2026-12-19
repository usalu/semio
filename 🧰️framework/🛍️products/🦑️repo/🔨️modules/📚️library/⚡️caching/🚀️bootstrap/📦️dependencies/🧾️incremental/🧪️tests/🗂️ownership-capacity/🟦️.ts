/** 🗂️ A workspace with more settled listings than the index bound keeps its first rows in byte order instead of losing the whole index: a refused index made every ensure and lock walk the whole workspace again (over a million steps, exclusively). */
import {expect,test} from "bun:test";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {decodeOwnershipIndexV1,encodeOwnershipIndexV1} from "../../🟦️.ts";

const policy=schema.$defs.Protocol.const.ownership;
const rows=(count:number)=>Array.from({length:count},(_,index)=>({path:"/w/d"+String(index).padStart(8,"0"),stamp:"1:2:3:4:5",count:0,entries:[]}));
const name=(index:number)=>"/w/d"+String(index).padStart(8,"0");

test("an index past the row bound keeps exactly the bound rows in byte order and decodes back",()=>{
 const {evidence,bytes}=encodeOwnershipIndexV1("/w",rows(25),{...policy,maximumRows:10});
 expect(evidence.rows).toBe(10);
 const back=decodeOwnershipIndexV1("/w",bytes,evidence);
 expect(back.map(row=>row.path)).toEqual(Array.from({length:10},(_,index)=>name(index)));
});

test("an index past the byte bound is cut to rows that fit instead of being refused",()=>{
 const whole=encodeOwnershipIndexV1("/w",rows(100));
 const cut=encodeOwnershipIndexV1("/w",rows(100),{...policy,maximumEvidenceBytes:Math.floor(whole.bytes.length/2)});
 expect(cut.evidence.rows).toBeGreaterThan(0);expect(cut.evidence.rows).toBeLessThan(100);
 expect(cut.bytes.length).toBeLessThanOrEqual(Math.floor(whole.bytes.length/2));
 expect(decodeOwnershipIndexV1("/w",cut.bytes,cut.evidence)[0]!.path).toBe(name(0));
});

test("an index within every bound is kept whole and the schema keeps the real bounds",()=>{
 expect(encodeOwnershipIndexV1("/w",rows(10)).evidence.rows).toBe(10);
 expect(policy.maximumRows).toBeGreaterThan(0);expect(policy.truncationMargin).toBeLessThan(1);
});
