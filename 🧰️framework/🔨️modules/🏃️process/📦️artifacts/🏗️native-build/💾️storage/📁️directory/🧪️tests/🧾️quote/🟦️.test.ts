/** 🧾️ Contract: the ceiling of one owner's charge (`quote`) is admitted while it fits the filesystem and the measured tree is within the cap, whatever the partition holds beside its owners; a spot reservation of the same bytes still has to fit beside the tree, and a quote leaves no residue in the running estimate. The admitted answers repeat in SQLite.
 * @see ../../🧬️schema/🔣️.json `MeterRequest` */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import fixture from"./🔣️.json" with{type:"json"};
import{createNativeDirectoryMeterV1}from"../../🟦️.ts";

const sql=new Database(":memory:"),limits=fixture.limits;
const oracle=(mode:string,measured:number,request:number)=>Boolean((sql.query(mode==="quote"?"select ?1<=?3 and ?2<=?4 admitted":"select ?1+?2<=?3 and ?2<=?4 admitted").get(measured,request,limits.maximumPhysicalBytes,limits.filesystemBytes)as{admitted:number}).admitted);

test("every row is admitted or refused as the SQLite oracle says",async()=>{
 for(const row of fixture.rows){
  const meter=createNativeDirectoryMeterV1({root:"/unused",...limits,now:()=>0,measure:()=>row.measured});
  const outcome=await meter.admit({mode:row.mode,requestBytes:row.requestBytes}).then(()=>true,(error:Error)=>{expect(error.message,row.id).toContain("Directory partition capacity exceeded");return false;});
  expect(outcome,row.id).toBe(row.admitted);expect(oracle(row.mode,row.measured,row.requestBytes),row.id).toBe(row.admitted);
 }
});

test("a quote leaves no residue: the next commit and recheck pass and a spot reservation sees only the measured tree",async()=>{
 const row=fixture.afterQuote;let measured=row.measured;const meter=createNativeDirectoryMeterV1({root:"/unused",...limits,now:()=>0,measure:()=>measured});
 await meter.admit({mode:"quote",requestBytes:row.quote});
 await expect(meter.admit({mode:"recheck",requestBytes:0})).resolves.toBeUndefined();await expect(meter.admit({mode:"commit",requestBytes:0})).resolves.toBeUndefined();
 await expect(meter.admit({mode:"reserve",requestBytes:row.reserveBytes})).resolves.toBeUndefined();
 expect(oracle("reserve",row.measured,row.reserveBytes)).toBe(true);
});

test("a malformed quote is refused as a closed request",async()=>{
 const meter=createNativeDirectoryMeterV1({root:"/unused",...limits,measure:()=>0});
 await expect(meter.admit({mode:"quote"})).rejects.toThrow("Closed directory meter request");await expect(meter.admit({mode:"quote",requestBytes:-1})).rejects.toThrow("Closed directory meter request");
});
