import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import{createNativeImageDarwinReclaimPortV1,reclaimNativeImageV1}from"../🟦️.ts";

test("strict Darwin detach never forces a busy image during work or cleanup",async()=>{
 const rows=JSON.parse(readFileSync(new URL("./strict-detach.json",import.meta.url),"utf8"));
 using oracle=new Database(":memory:");
 const query=oracle.query("SELECT CASE WHEN $strict THEN 1 WHEN $cleanup OR $latched OR $quiescent THEN 2 ELSE 1 END AS calls");
 for(const row of rows){
  const seen:string[]=[],port=createNativeImageDarwinReclaimPortV1({image:"/i/fixed.dmg",cwd:"/",strictNonforced:row.strict,quiescent:row.quiescent,latched:()=>row.latched,run:async(_program,args)=>{seen.push(args.join(" "));if(args[0]==="info")return `<?xml version="1.0"?><plist version="1.0"><dict><key>images</key><array><dict><key>image-path</key><string>/i/fixed.dmg</string><key>system-entities</key><array><dict><key>dev-entry</key><string>/dev/d</string><key>mount-point</key><string>/m</string></dict></array></dict></array></dict></plist>`;if(args.join(" ")==="detach /dev/d")throw Error("Resource busy");return "";}});
  await port.attachedDevice();await port.detach("/dev/d",row.cleanup?"cleanup":undefined).catch(()=>{});
  const calls=seen.filter(line=>line.startsWith("detach"));
  expect(calls.length).toBe((query.get({$strict:+row.strict,$cleanup:+row.cleanup,$latched:+row.latched,$quiescent:+row.quiescent}) as {calls:number}).calls);
  expect(calls).toEqual(row.expected);
 }
});


test("an ambiguous strict parent detach reconciles the canonical mount and preserves errors",async()=>{
 const rows=JSON.parse(readFileSync(new URL("./strict-recovery.json",import.meta.url),"utf8"));
 using oracle=new Database(":memory:");
 const query=oracle.query("SELECT $inventory IS NULL AS attach, $inventory = 'different' OR $recoveryFailure AS rollbackFailure");
 for(const row of rows){
  const calls:string[]=[],original=Error("detach failed"),rollback=Error("rollback failed");
  const port={mountsCanonically:true,reconcileFailedDetach:true,allocatedBytes:()=>100,attachedDevice:async(phase?:"cleanup")=>{calls.push(phase?"inventory cleanup":"inventory");return phase?(row.inventory==="none"?null:row.inventory==="same"?"/dev/d":"/dev/other"):"/dev/d";},detach:async()=>{calls.push("detach");throw original;},attach:async(phase?:"cleanup")=>{calls.push(phase?"attach cleanup":"attach");if(row.recoveryFailure)throw rollback;},dispose:()=>{calls.push("dispose");}};
  let error:unknown;try{await reclaimNativeImageV1(port,{check:()=>{}});}catch(caught){error=caught;}
  const expected=query.get({$inventory:row.inventory==="none"?null:row.inventory,$recoveryFailure:+row.recoveryFailure}) as {attach:number;rollbackFailure:number};
  expect(calls.includes("attach cleanup")).toBe(Boolean(expected.attach));
  expect(calls).toEqual(row.calls);
  if(expected.rollbackFailure){expect(error).toBeInstanceOf(AggregateError);expect((error as AggregateError).errors[0]).toBe(original);if(row.recoveryFailure)expect((error as AggregateError).errors[1]).toBe(rollback);}
  else expect(error).toBe(original);
 }
});
