/** 🧪 Keeps a reparented owned child in teardown custody and waits for verified death. */
import {test, expect} from "bun:test";
import {resolve} from "node:path";
const path = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧹️reap/🟨️.mjs");
const {createReaperV1}=await import(path);
test("reparented child remains tracked through verified hard kill",async()=>{
 let polls=0,dead=false;
 const sent=[];
 const list=()=>++polls===1?[{pid:48101,ppid:1},{pid:48102,ppid:48101}]:dead?[]:[{pid:48102,ppid:1}];
 const read=pid=>pid===48101?(polls===1?101:"gone"):dead?"gone":102;
 const send=(pid,signal)=>{sent.push([pid,signal]);if(pid===48102&&signal==="SIGKILL")setTimeout(()=>{dead=true;},20);};
 const reaper=createReaperV1({list,read,send,alive:pid=>read(pid)!=="gone",graceMilliseconds:1,reconcileMilliseconds:100});
 await reaper.reap({pids:[48101]});
 expect(sent).toContainEqual([48102,"SIGKILL"]);
 expect(dead).toBe(true);
});

test("reused PID is never signalled",async()=>{
 let polls=0;const sent=[];
 const list=()=>++polls===1?[{pid:48111,ppid:1},{pid:48112,ppid:48111}]:[{pid:48112,ppid:1}];
 const read=pid=>pid===48111?(polls===1?111:"gone"):polls===1?112:999;
 const reaper=createReaperV1({list,read,send:(pid,signal)=>sent.push([pid,signal]),alive:pid=>read(pid)!=="gone",graceMilliseconds:1,reconcileMilliseconds:100});
 await reaper.reap({pids:[48111]});
 expect(sent).not.toContainEqual([48112,"SIGKILL"]);
});
test("unreadable identity fails closed",async()=>{
 const reaper=createReaperV1({list:()=>[{pid:48121,ppid:1}],read:()=>"unknown",send:()=>{throw new Error("unsafe signal")},graceMilliseconds:0,reconcileMilliseconds:10});
 await expect(reaper.reap({pids:[48121]})).rejects.toThrow("unreadable");
});
test("live survivor fails after bounded reconciliation",async()=>{
 const reaper=createReaperV1({list:()=>[{pid:48131,ppid:1}],read:()=>131,send:()=>{},alive:()=>true,graceMilliseconds:0,reconcileMilliseconds:10});
 await expect(reaper.reap({pids:[48131]})).rejects.toThrow("could not be verified");
});
