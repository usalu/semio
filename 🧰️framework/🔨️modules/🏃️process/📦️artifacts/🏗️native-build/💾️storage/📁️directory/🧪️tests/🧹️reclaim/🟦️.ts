/** 🧹️ Contract: a partition at or over its quota refuses every metered admission (reserve, commit, recheck) but admits the declared removal-only `reclaim` at zero request bytes, and the reclamation frees the space a normal reserve then gets. The accepted answers repeat in SQLite and the freed bytes are counted on a real directory tree.
 * @see ../../🧬️schema/🔣️.json `MeterRequest` */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{mkdirSync,mkdtempSync,rmSync,writeFileSync,readdirSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import corpus from"./📥️.json" with{type:"json"};
import schema from"./🔣️.json" with{type:"json"};
import{createNativeDirectoryMeterV1}from"../../🟦️.ts";
import{removalOnlyNativeStoragePortV1,type NativeStoragePortV1}from"../../../🔌️port/🟦️.ts";

const sql=new Database(":memory:"),limits=corpus.limits,refused="Directory partition capacity exceeded";
const fits=(used:number,request:number)=>Boolean((sql.query("select ?1+?2<=?3 accepted").get(used,request,limits.maximumPhysicalBytes)as{accepted:number}).accepted);

test("the fixture is closed",()=>{expect(new Ajv({strict:true}).validate(schema,corpus)).toBe(true);});

test("a full meter refuses every metered mode but admits removal-only reclamation, then admits a normal reserve once space is freed",async()=>{
 const row=corpus.full;let physical=row.measured;const meter=createNativeDirectoryMeterV1({root:"/unused",...limits,now:()=>0,measure:()=>physical});
 expect(fits(row.measured,row.request)).toBe(row.accepted);
 for(const mode of corpus.modes)await expect(meter.admit({mode,requestBytes:mode==="reserve"?row.request:0})).rejects.toThrow(refused);
 await expect(meter.admit({mode:"reclaim",requestBytes:0})).resolves.toBeUndefined();
 await expect(meter.admit({mode:"reclaim",requestBytes:row.request})).rejects.toThrow("Removal-only");
 physical=row.measured-row.freed;expect(fits(physical,row.request)).toBe(row.acceptedAfter);
 await expect(meter.admit({mode:"commit",requestBytes:0})).resolves.toBeUndefined();
 await expect(meter.admit({mode:"reserve",requestBytes:row.request})).resolves.toBeUndefined();
});

test("a partition exactly at its quota still admits a zero-byte reclaim and no reserve",async()=>{
 const row=corpus.exact,meter=createNativeDirectoryMeterV1({root:"/unused",...limits,now:()=>0,measure:()=>row.measured});
 await expect(meter.admit({mode:"reclaim",requestBytes:0})).resolves.toBeUndefined();await expect(meter.admit({mode:"reserve",requestBytes:1})).rejects.toThrow(refused);
});

test("reclamation of a real over-quota tree frees the bytes the next reserve needs",async()=>{
 const row=corpus.full,directory=mkdtempSync(join(tmpdir(),"reclaim-")),root=join(directory,"m");
 try{
  mkdirSync(root);row.files.forEach((size,index)=>writeFileSync(join(root,"f"+index),Buffer.alloc(size)));
  let clock=0;const meter=createNativeDirectoryMeterV1({root,...limits,now:()=>clock,measure:()=>readdirSync(root).reduce((sum,name)=>sum+row.files[Number(name.slice(1))]!,0)});
  await expect(meter.admit({mode:"reserve",requestBytes:row.request})).rejects.toThrow(refused);
  await meter.admit({mode:"reclaim",requestBytes:0});for(const index of row.removed)rmSync(join(root,"f"+index));
  clock+=60_000;await meter.admit({mode:"reclaim",requestBytes:0});
  const left=readdirSync(root).reduce((sum,name)=>sum+row.files[Number(name.slice(1))]!,0);expect(fits(left,row.request)).toBe(true);
  await expect(meter.admit({mode:"reserve",requestBytes:row.request})).resolves.toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the removal-only port turns every admission into a zero-byte reclaim and refuses any byte request",async()=>{
 const seen:string[]=[],port={measure:async(_:unknown,request:{mode:string;requestBytes:number})=>{seen.push(request.mode+":"+request.requestBytes);},tag:"inner"}as unknown as NativeStoragePortV1,narrowed=removalOnlyNativeStoragePortV1(port),backing={}as never,control={}as never;
 await narrowed.measure!(backing,{mode:"recheck",requestBytes:0},control);await narrowed.measure!(backing,{mode:"commit",requestBytes:0},control);await narrowed.measure!(backing,{mode:"reserve",requestBytes:0},control);
 await expect(narrowed.measure!(backing,{mode:"reserve",requestBytes:1},control)).rejects.toThrow("Removal-only");
 expect(seen).toEqual(["reclaim:0","reclaim:0","reclaim:0"]);expect((narrowed as unknown as{tag:string}).tag).toBe("inner");
});
