/** 📈️ A supplementary cargo-growth reservation is linked only to the named ancestor grant; independent nested grants stay independent. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {fileURLToPath} from "node:url";
import {decideHostWardenV1,grantedWardenSubjectsV1,HOST_WARDEN_POLICY_V1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {readHostWardenGrantsV1} from "../../🔁️loop/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const row=(pid:number,parent:number,mb:number):HostWardenRowV1=>({pid,parent,group:1,memoryKilobytes:mb*1024,stopped:false,elapsedSeconds:1,start:String(pid),command:"worker"});
const subject=(pid:number,megabytes:number):HostWardenSubjectV1=>({id:String(pid),pid,kind:"worker",rank:1,elapsedSeconds:1,megabytes,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true});
const rows=[row(10,1,100),row(11,10,fixture.worker),row(12,10,100)],subjects=[subject(11,fixture.worker),subject(12,100)];
const grants=[{id:"parent",pid:10,reservedMegabytes:fixture.parent},{id:"growth",pid:11,reservedMegabytes:fixture.growth,parentId:"parent"},{id:"independent",pid:12,reservedMegabytes:fixture.independent}];
const lookup=(items:readonly HostWardenSubjectV1[],pid:number)=>items.find(item=>item.pid===pid)!.grantMegabytes;
const host={totalMegabytes:16384,availableMegabytes:fixture.available,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal" as const,swapFreeMegabytes:4096,swapVolumeFreeMegabytes:50000};
const actions=(items:readonly HostWardenSubjectV1[])=>decideHostWardenV1(HOST_WARDEN_POLICY_V1,host,items,{level:"calm",calmTicks:10}).actions;

test("linked supplemental grants shelter the child and fund the measured parent tree",()=>{
 const db=new Database(":memory:");
 try{
  const expected=(db.query("select ?1 + ?2 as total").get(fixture.parent,fixture.growth) as {total:number}).total;
  const result=grantedWardenSubjectsV1(rows,subjects,grants,1000);
  expect(lookup(result,11)).toBe(expected);expect(lookup(result,10)).toBe(expected);const unused=(db.query("select ?1 + ?2 - (?3 + ?4) as unused").get(fixture.parent,fixture.growth,100,fixture.worker) as {unused:number}).unused;
  expect(lookup(result,12),"an independent grant below the parent is covered by its own reservation and the part of the parent that the parent does not use").toBe(fixture.independent+unused);
  expect(actions([result.find(item=>item.pid===11)!])).toEqual([]);
  expect(actions([{...result.find(item=>item.pid===12)!,grantMegabytes:fixture.independent,megabytes:fixture.worker}]).some(action=>action.action==="suspend")).toBe(true);
  expect(actions([{...result.find(item=>item.pid===12)!,megabytes:fixture.worker}]),"covered by the unused part of its parent it is no victim").toEqual([]);
  const multiple=grantedWardenSubjectsV1(rows,subjects,[...grants,{id:"extra",pid:11,reservedMegabytes:10,parentId:"parent"}],1000);
  expect(lookup(multiple,11)).toBe(expected+10);expect(lookup(multiple,10)).toBe(expected+10);
  const unrelated=grantedWardenSubjectsV1(rows,subjects,[...grants.slice(0,2),{...grants[2]!,parentId:"growth"}],1000);
  expect(lookup(unrelated,12)).toBe(fixture.independent+unused);
 }finally{db.close();}
});

test("the reader identifies only labeled cargo-growth records as supplementary",()=>{
 const listed=readHostWardenGrantsV1(fileURLToPath(new URL("./🧫️fixtures/warden",import.meta.url)));
 expect(listed.find(grant=>grant.id==="growth")?.parentId).toBe("parent");
 expect(listed.find(grant=>grant.id==="other")?.parentId).toBeUndefined();
});
