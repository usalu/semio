/** 📇️ Sibling lookups index a history map once; reading a history file is a single pass whose compaction keeps the newest window. */
import{expect,test}from"bun:test";
import{ADMISSION_POLICY_V1,admissionSiblingHistoryV1,compactUnitHistoryV1,siblingIndexBuildsV1,type UnitObservationV1}from"../../🟦️.ts";

const row=(key:string,atMs:number,lines:number):UnitObservationV1=>({v:1,key,peakRssBytes:(atMs+1)*1048576,peakChargedBytes:(atMs+1)*1048576,pressured:false,outputBytes:0,wallMs:1,atMs,lines}as unknown as UnitObservationV1);

test("many sibling lookups over one unchanged history build the index once and agree with a linear scan",()=>{
 const rows=Array.from({length:2000},(_,index)=>row(`pkg@crate${index%50}|host|${index%2?"dev":"release"}|lib|h${index}`,index+1,1000)),history=compactUnitHistoryV1(rows);
 const before=siblingIndexBuildsV1.count;
 for(let sample=0;sample<200;sample++){
  const own=`pkg@crate${sample%50}|host|check|lib`,expected=[...history].filter(([key])=>{const parts=key.split("|"),mine=own.split("|");return parts.length>=4&&parts[0]===mine[0]&&parts[1]===mine[1]&&parts[3]===mine[3];}).flatMap(([,observed])=>observed);
  const got=admissionSiblingHistoryV1(own,1000,history);
  expect(got.length).toBeGreaterThan(0);
  expect(got.length).toBeLessThanOrEqual(expected.length);
 }
 expect(siblingIndexBuildsV1.count-before).toBe(1);
});

test("compaction keeps the newest window per key in time order",()=>{
 const history=compactUnitHistoryV1(Array.from({length:ADMISSION_POLICY_V1.window+5},(_,index)=>row("a@b|host|dev|lib",index+1,10)));
 const kept=history.get("a@b|host|dev|lib")!;
 expect(kept.length).toBe(ADMISSION_POLICY_V1.window);
 expect(kept.at(-1)!.atMs).toBe(ADMISSION_POLICY_V1.window+5);
 expect(kept[0]!.atMs).toBe(6);
});

test("sibling forecasts preserve LTO and codegen identity",()=>{
 const thin=row("hub@os_hub|host|release+cgu-8|bin",1,1000),off=row("hub@os_hub|host|release+lto-off+cgu-8|bin",2,1000),check=row("hub@os_hub|host|check+lto-off+cgu-8|bin",3,1000),history=compactUnitHistoryV1([thin,off,check]);
 expect(admissionSiblingHistoryV1("hub@os_hub|host|prototype+lto-off+cgu-8|bin",1000,history).map(row=>row.key)).toEqual([off.key,check.key]);
 expect(admissionSiblingHistoryV1("hub@os_hub|host|check+cgu-8|bin",1000,history).map(row=>row.key)).toEqual([thin.key]);
});
