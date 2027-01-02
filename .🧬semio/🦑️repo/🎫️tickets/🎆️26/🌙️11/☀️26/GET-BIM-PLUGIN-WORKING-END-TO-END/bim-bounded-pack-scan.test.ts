import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
const g=join(import.meta.dirname,"🗑️generated"),stage=join(g,"bim-bounded-pack-scan-stage"),review=JSON.parse(readFileSync(join(stage,"review.json"),"utf8"));
const source=readFileSync(join(stage,review.changes[0].after),"utf8"),code=new Bun.Transpiler({loader:"ts"}).transformSync(source),scanner=await import("data:text/javascript;base64,"+Buffer.from(code).toString("base64"));
const receipt=JSON.parse(readFileSync(join(g,"bim-candidate-source-1625.json"),"utf8")),pack=await import(join(receipt.root,"🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const vectors=JSON.parse(readFileSync(join(import.meta.dirname,"bim-bounded-pack-scan-vectors.json"),"utf8"));
const base={maxBytes:4096,maxDepth:32,maxNodes:1000,maxSymbols:100};
function run(bytes:Uint8Array,limits=base,budget=1){const scan=scanner.createBoundedPackScannerV1(bytes,limits);let result:any;let calls=0;do{result=scan.step(budget);expect(result.operations).toBeLessThanOrEqual(budget);expect(++calls).toBeLessThan(2000)}while(result.state==="pending");return result}
for(const row of vectors)test("bounded pack "+row.name,()=>{
 const bytes=pack.encodePackValue(row.value),limits={...base,maxDepth:row.maxDepth,maxNodes:row.maxNodes};
 const db=new Database(":memory:");try{const expected=db.query("SELECT CASE WHEN ?1<=?2 AND ?3<=?4 THEN 'done' ELSE 'invalid' END AS state").get(row.requiredDepth,row.maxDepth,row.requiredNodes,row.maxNodes) as {state:string};expect(expected.state).toBe(row.expected);expect(run(bytes,limits).state).toBe(row.expected)}finally{db.close()}
});
test("canonical integer, bytes, unicode and wide object remain bounded per step",()=>{
 const value={integer:pack.packUInt(18446744073709551615n),bytes:new Uint8Array(1024),unicode:"東京",items:Array.from({length:80},(_,i)=>i)},bytes=pack.encodePackValue(value);
 expect(run(bytes,base,3).state).toBe("done");
});
test("truncated, excessive counts, trailing data and non-pack input fail closed",()=>{
 const good=pack.encodePackValue({kind:"test",value:[1,2,3]});
 for(const bad of [good.subarray(0,good.length-1),new Uint8Array([0x80]),new Uint8Array([0xff,0xff,0xff,0xff,0xff,0xff,0xff,0xff,0xff,0x02]),new Uint8Array([...good,0]),new Uint8Array([0,1,1,0x11,0xff])])expect(run(bad).state).toBe("invalid");
});
test("limit and operation budgets cannot be bypassed",()=>{
 const bytes=pack.encodePackValue({a:1});expect(()=>scanner.createBoundedPackScannerV1(bytes,{...base,maxBytes:1})).toThrow();
 const scan=scanner.createBoundedPackScannerV1(bytes,base);for(const n of [0,-1,4097,1.5])expect(()=>scan.step(n)).toThrow();
 if(typeof SharedArrayBuffer!=="undefined")expect(()=>scanner.createBoundedPackScannerV1(new Uint8Array(new SharedArrayBuffer(8)),base)).toThrow();
});

test("limits are captured and cannot be widened between turns",()=>{
 const mutable={...base,maxNodes:2};const scan=scanner.createBoundedPackScannerV1(pack.encodePackValue({a:1}),mutable);mutable.maxNodes=1000;let result:any;do{result=scan.step(1)}while(result.state==="pending");expect(result.state).toBe("invalid");
});

test("canonical encoding and bounded scanner agree across deterministic nested vectors",()=>{
 let seed=0x9e3779b9;const next=()=>{seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;return seed>>>0};
 const value=(depth:number):any=>{const pick=next()%6;if(depth>3||pick===0)return (next()%2)===0?null:(next()%1000);if(pick===1)return "value-"+(next()%50);if(pick===2)return (next()%2)===0;if(pick===3)return Array.from({length:next()%5},()=>value(depth+1));const out:Record<string,unknown>={};for(let n=next()%5;n>0;n--)out["k"+(next()%16)]=value(depth+1);return out};
 for(let i=0;i<200;i++){const bytes=pack.encodePackValue(value(0));expect(run(bytes,base,7).state).toBe("done");expect(()=>pack.decodePackValue(bytes)).not.toThrow()}
});
test("structurally accepted bounded mutations remain decodable by the canonical decoder",()=>{
 let seed=0x12345678;const next=()=>{seed^=seed<<13;seed^=seed>>>17;seed^=seed<<5;return seed>>>0};const original=pack.encodePackValue({kind:"prepareReplacement",value:[1,true,"東京",{nested:4}]});
 for(let i=0;i<200;i++){const bytes=original.slice();bytes[next()%bytes.length]=next()&255;if(run(bytes,base,16).state==="done")expect(()=>pack.decodePackValue(bytes)).not.toThrow()}
});

test("late duplicate kind and repeated record fields defeat prefix-only classification",()=>{
 const str=(s:string)=>{const b=new TextEncoder().encode(s);return [7,b.length,...b]},map=(kind:string)=>[16,1,...str("kind"),...str(kind)];
 const duplicate=new Uint8Array([0,1,1,17,16,2,...str("kind"),...str("open"),...str("kind"),...str("prepareReplacement")]);
 const repeated=new Uint8Array([0,2,1,17,...map("open"),1,17,...map("prepareReplacement")]);
 for(const bytes of [duplicate,repeated]){expect(run(bytes,base,1).state).toBe("done");expect((pack.decodePackValue(bytes) as any).kind).toBe("prepareReplacement")}
});

test("a tiny view cannot retain a backing buffer larger than the captured byte limit",()=>{
 const oversized=new ArrayBuffer(8192),tiny=new Uint8Array(oversized,0,1);expect(()=>scanner.createBoundedPackScannerV1(tiny,base)).toThrow();
});

test("resizable backing buffers are not retained across turns",()=>{
 const buffer=new ArrayBuffer(8,{maxByteLength:16});if((buffer as any).resizable)expect(()=>scanner.createBoundedPackScannerV1(new Uint8Array(buffer),base)).toThrow();
});

test("the real ordinary archive request exceeds the proposed replacement cap",async()=>{
 const archive=await import(join(receipt.root,"🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts")),actor=await import(join(receipt.root,"🧰️framework/🔨️modules/🛰️backbone/🎭️artifact-actor/🟦️.ts"));
 const source=readFileSync(join(receipt.root,"🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts"),"utf8"),a=source.indexOf("function withWireMagic("),b=source.indexOf("\n/**",source.indexOf("export function encodeBackboneWorkerRequest(",a));expect(a).toBeGreaterThan(-1);expect(b).toBeGreaterThan(a);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(a,b).replace("export function encodeBackboneWorkerRequest","function encodeBackboneWorkerRequest"));
 const encode=new Function("BACKBONE_WORKER_WIRE_MAGIC","wireArtifactActorMsg","encodePackValue",code+";return encodeBackboneWorkerRequest")(1,actor.wireArtifactActorMsg,pack.encodePackValue);
 const bytes=archive.encodeDocumentArchiveBytes({parent_pack:new Uint8Array(300000),parent_spr:[],members:[]}),wire=encode({kind:"send",documentId:"d",clientInstanceId:"00000000-0000-4000-8000-000000000001",message:{kind:"localDocumentArchive",archive:bytes}});
 expect(archive.DOCUMENT_ARCHIVE_MAXIMUM_BYTES).toBe(134217728);expect(bytes.length).toBeGreaterThan(262144);expect(wire.length).toBeGreaterThan(262144);expect(wire[0]).toBe(1);expect((pack.decodePackValue(wire.subarray(1)) as any).kind).toBe("send");expect(run(wire.subarray(1),{...base,maxBytes:400000},16).state).toBe("done");
});

test("language-neutral limit and progress schema rejects out-of-range values",async()=>{
 const {default:Ajv}=await import("ajv"),row=review.changes.find((item:any)=>item.path.endsWith("🧬️.json"));expect(row).toBeDefined();const shape=JSON.parse(readFileSync(join(stage,row.after),"utf8")),valid=new Ajv({strict:false}).compile(shape);
 expect(valid(base)).toBe(true);expect(valid({...base,maxDepth:257})).toBe(false);expect(valid({state:"pending",offset:1,operations:1})).toBe(true);expect(valid({state:"pending",offset:-1,operations:1})).toBe(false);expect(valid({state:"done",offset:1,operations:4097})).toBe(false);
});
