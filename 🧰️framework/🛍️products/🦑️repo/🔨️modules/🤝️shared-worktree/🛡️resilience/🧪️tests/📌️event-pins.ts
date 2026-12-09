/** 📌️ The version-keyed pin of the code that reads an event version: a stuck reader finds it in a plain file beside the snapshots, and pruning never removes it. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {eventVersionV1} from "../../📒️journal/🟦️.ts";
import {createFailuresV1,listStoreCodeForUpgradeV1,pinEventVersionV1,pruneStoreCodeV1,readEventPinsV1,storeCodeDirectoryV1} from "../🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const digest=(index:number):string=>index.toString(16).padStart(64,"0");
const snapshot=(store:string,index:number,createdMs:number):void=>{
 const directory=join(storeCodeDirectoryV1(store),digest(index));
 mkdirSync(join(directory,"files"),{recursive:true});
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest:digest(index),createdMs,moduleRoot:"m",files:[]}));
};

test("a pinned snapshot is tried first, survives pruning and a damaged pin file reads as no pin",async()=>{
 const store=mkdtempSync(join(tmpdir(),"pins-"));roots.push(store);
 for(const index of [1,2,3])snapshot(store,index,index*1000);
 expect(await readEventPinsV1(store)).toEqual({});
 await pinEventVersionV1(store,digest(1));
 expect(await readEventPinsV1(store)).toEqual({[String(eventVersionV1)]:digest(1)});
 expect((await listStoreCodeForUpgradeV1(store)).map(item=>item.digest)).toEqual([digest(1),digest(3),digest(2)]);
 expect(await pruneStoreCodeV1(store,1)).toEqual([digest(2)]);
 writeFileSync(join(storeCodeDirectoryV1(store),"..","event-pins.json"),"{not json");
 expect(await readEventPinsV1(store)).toEqual({});
});

test("the failure tracker keeps the words of the most recent distinct failures, bounded, newest first",()=>{
 let clock=0;
 const failures=createFailuresV1({now:()=>++clock});
 for(let index=0;index<20;index++)failures.note(`error:p${index}:EACCES`,`EACCES open ${"y".repeat(400)}`);
 failures.note("error:p19:EACCES","again");
 const recent=failures.recent();
 expect(recent.length).toBe(16);
 expect(recent[0]).toMatchObject({key:"error:p19:EACCES",message:"again",count:2});
 expect(recent.at(-1)!.key).toBe("error:p4:EACCES");
 expect(recent.every(row=>row.message.length<=300)).toBe(true);
});
