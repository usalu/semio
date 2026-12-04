import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import schema from"../../🧬️schema/🔣️.json";
import checkpoint from"./🔣️checkpoint.json";
import{registerSliceReportSourceV1,sliceReadStepV1,describeSliceReadStepV1}from"../../🟨️.mjs";

/** 🧭️ Contract: the inventory step counts the seconds since it last made progress (an owner check, a verified memo row, an observation of this read) against its stall bound, and counts observations of this read, not of the process. */
test("inventory done is the quiet time, reset by every kind of progress, and observations are counted from the step start",async()=>{
 let interned=5000,checks=0,rows=0,admitted=0;
 const remove=registerSliceReportSourceV1("caches",()=>({interned}));
 try{
  await sliceReadStepV1("inventory",async()=>{
   const base=performance.now(),at=(seconds:number)=>describeSliceReadStepV1(base+seconds*1000)!;
   expect(at(0).phase).toContain("(0 distinct source observations)");
   expect(at(100).done).toBe(100);
   interned=5040;
   expect(at(100).phase).toContain("(40 distinct source observations)");expect(at(100).done).toBe(0);
   expect(at(250).done).toBe(150);
   checks=1;
   expect(at(250).done).toBe(0);expect(at(250).phase).toContain("1 completed owner checks");
   rows=64;
   expect(at(300).done).toBe(0);expect(at(300).phase).toContain("64 verified memo rows");
   admitted=949;
   expect(at(300).done).toBe(0);expect(at(300).phase).toContain("949 owners admitted)");expect(at(300).phase).toContain("949 zugelassene Projekte");
   expect(at(1500).done).toBe(1200);expect(at(1500).total).toBe(600);
  },{},()=>({version:1,active:{phase:"scoped-discovery",elapsedMilliseconds:0,completedOwners:checks,...(admitted?{admittedOwners:admitted}:{}),...(rows?{verifiedMemoRows:rows}:{})},completed:[]}));
 }finally{remove();}
});

/** 🧾️ Reports validated owner restores without treating telemetry as fresh work. */
test("the inventory reports validated owner checkpoint restores without resetting its stall clock",async()=>{
 const db=new Database(":memory:");
 db.exec("create table reports(restored integer, memo integer, discovered integer)");
 const validate=new Ajv({strict:true}).compile({definitions:schema.definitions,$ref:"#/definitions/InventoryAwait"});
 const remove=registerSliceReportSourceV1("caches",()=>({interned:100}));
 let count=0,memo=0,discovered=0;
 const diagnostics=()=>({version:1,active:{phase:"scoped-discovery",elapsedMilliseconds:0,completedOwners:5,checkpointRestoredOwners:count,memoizedOwners:memo,discoveredOwners:discovered},completed:[]});
 try{
  await sliceReadStepV1("inventory",async()=>{
   const base=performance.now();
   for(const row of checkpoint){
    count=row.restored;memo=row.memo;discovered=row.discovered;
    expect(validate(diagnostics())).toBe(true);
    db.query("insert into reports values (?,?,?)").run(count,memo,discovered);
    const expected=db.query("select max(restored) visible, max(memo) memo, max(discovered) discovered from reports").get();
    expect(expected).toEqual({visible:row.visible,memo:row.visibleMemo,discovered:row.visibleDiscovered});
    const report=describeSliceReadStepV1(base+row.elapsed*1000)!;
    expect(report.done).toBe(row.elapsed);
    expect(report.phase).toContain(`${row.visible} restored owner checkpoints`);
    expect(report.phase).toContain(`${row.visible} wiederhergestellte Projektprüfpunkte`);
    expect(report.phase).toContain(`${row.visibleMemo} memoized, ${row.visibleDiscovered} discovered`);
    expect(report.phase).toContain(`${row.visibleMemo} aus dem Memo übernommen, ${row.visibleDiscovered} ermittelt`);
   }
  },{},diagnostics);
 }finally{remove();db.close();}
});
