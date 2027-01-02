import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./parametric-checkpoint.schema.json";
import fixture from "./parametric-checkpoint.fixture.json";

const HEADER=55, SLOT=263, LENGTH=HEADER+16*SLOT, ZERO="0000000000000000";
const kinds=["waiting","requested","running","done","failed","cancelled"];
function encode(state:any):Buffer {
  const b=Buffer.alloc(LENGTH); b.write("PQ01",0); b[4]=1; b[5]=state.entries.length;
  Buffer.from(state.queue,"hex").copy(b,6); b.writeUInt32BE(state.round,14); b.writeUInt32BE(state.attempts,18);
  b[22]=state.end; Buffer.from(state.base,"hex").copy(b,23);
  for (const [i,e] of state.entries.entries()) {
    const o=HEADER+i*SLOT; b[o]=e.settings.length;
    for (const [j,s] of e.settings.entries()) {
      const p=o+1+j*14; b[p]=s.parameter; b[p+1]=s.target===null?0:1;
      b.writeUInt32BE(s.target??0,p+2); Buffer.from(s.bits,"hex").copy(b,p+6);
    }
    b[o+43]=kinds.indexOf(e.status.kind); Buffer.from(e.computed,"hex").copy(b,o+44);
    const p=o+76, x=e.status;
    if(x.kind==="running") {Buffer.from(x.run,"hex").copy(b,p);Buffer.from(x.completed,"hex").copy(b,p+8);
      b[p+16]=x.total===null?0:1; if(x.total!==null)Buffer.from(x.total,"hex").copy(b,p+17);}
    if(x.kind==="failed") b[p]=x.failure;
    if(x.kind==="done") {x.values.forEach((v:string,j:number)=>Buffer.from(v,"hex").copy(b,p+8*j));
      if(x.basis!==null){b[p+104]=1;const currency=Buffer.from(x.basis.currency,"hex");b[p+105]=currency.length;currency.copy(b,p+106);
        x.basis.rates.forEach((r:string|null,j:number)=>{if(r!==null){b[p+122]|=1<<j;Buffer.from(r,"hex").copy(b,p+123+j*8)}});}}
  }
  return b;
}
function decode(b:Buffer):any {
  if(b.length!==LENGTH || b.subarray(0,4).toString()!=="PQ01" || b[4]!==1 || b[5]>16)throw Error("bad header");
  const state:any={queue:b.subarray(6,14).toString("hex"),round:b.readUInt32BE(14),attempts:b.readUInt32BE(18),end:b[22],base:b.subarray(23,55).toString("hex"),entries:[]};
  const bits=(p:number)=>b.subarray(p,p+8).toString("hex");
  for(let i=0;i<b[5];i++){const o=HEADER+i*SLOT,settings=[];if(b[o]>3 || b[o+43]>=kinds.length)throw Error("bad slot");
    for(let j=0;j<b[o];j++){const p=o+1+j*14;settings.push({parameter:b[p],target:b[p+1]?b.readUInt32BE(p+2):null,bits:bits(p+6)});}
    const p=o+76, kind=kinds[b[o+43]], status:any={kind,run:ZERO,completed:ZERO,total:null,failure:0,values:Array(13).fill(ZERO),basis:null};
    if(kind==="running"){status.run=bits(p);status.completed=bits(p+8);status.total=b[p+16]?bits(p+17):null;}
    if(kind==="failed")status.failure=b[p];
    if(kind==="done"){status.values=Array.from({length:13},(_,j)=>bits(p+8*j));if(b[p+104])status.basis={currency:b.subarray(p+106,p+106+b[p+105]).toString("hex"),rates:Array.from({length:8},(_,j)=>(b[p+122]&(1<<j))?bits(p+123+j*8):null)};}
    state.entries.push({settings,computed:b.subarray(o+44,o+76).toString("hex"),status});
  }
  return state;
}
test("schema, maximum reservation and independent sqlite byte accounting",()=>{
  expect(new Ajv().validate(schema,fixture)).toBe(true);
  const bytes=encode(fixture), wire="p1~"+bytes.toString("base64");
  expect(bytes.length).toBe(4263);expect(wire.length).toBe(5687);expect(wire.length).toBeLessThan(8192);
  expect(decode(Buffer.from(wire.slice(3),"base64"))).toEqual(fixture);
  const db=new Database(":memory:");
  const row=db.query("select length(?1) as n, hex(substr(?1,1,6)) as header, hex(substr(?1,24,32)) as revision, length(?2) as textbytes").get(bytes,wire) as any;
  expect(row.n).toBe(4263);expect(row.header).toBe("505130310110");expect(row.revision).toBe(fixture.base.toUpperCase());expect(row.textbytes).toBe(5687);
  const fields=db.query("select hex(substr(?1,?2,1)) as kind, hex(substr(?1,?3,32)) as computed, hex(substr(?1,?4,8)) as result").get(bytes,HEADER+5*SLOT+44,HEADER+5*SLOT+45,HEADER+5*SLOT+77) as any;
  expect(fields.kind).toBe("03");expect(fields.computed).toBe(fixture.entries[5].computed.toUpperCase());expect(fields.result).toBe(fixture.entries[5].status.values[0].toUpperCase());db.close();
});
test("preserves stale revisions, live tag and exact outcomes",()=>{
  const read=decode(encode(fixture));
  expect(read.queue).toBe("ffffffffffffffff");expect(read.round).toBe(4294967295);expect(read.attempts).toBe(4294967295);
  expect(read.entries[0].status.run).toBe("ffffffffffffffff");
  expect(read.entries[5].computed).not.toBe(read.base);
  expect(read.entries[5].status.values[0]).toBe("8000000000000000");
  expect(read.entries[5].status.basis.rates[1]).toBeNull();
  const next=structuredClone(fixture);next.entries[0].status={kind:"requested",run:ZERO,completed:ZERO,total:null,failure:0,values:Array(13).fill(ZERO),basis:null};
  expect(decode(encode(next))).toEqual(next);
});

test("full outcomes, empty discard and malformed header",()=>{
  const full=structuredClone(fixture); full.end=1;
  for(const entry of full.entries)entry.status=structuredClone(fixture.entries[5].status);
  expect(decode(encode(full))).toEqual(full);
  const discarded=structuredClone(fixture);discarded.entries=[];discarded.round=0;discarded.attempts=0;discarded.end=0;discarded.base="00".repeat(32);
  expect(decode(encode(discarded))).toEqual(discarded);
  expect(()=>decode(Buffer.alloc(LENGTH-1))).toThrow();
  const bad=encode(fixture);bad[5]=17;expect(()=>decode(bad)).toThrow();
});
