import {describe,expect,it} from "bun:test";
import {waitingCompilerChildLeaseV1} from "../⚙️ports.ts";
import {onScriptProcessWaitEdgeV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {hostTreeWaitsV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";

describe("compiler child queue wait",()=>{
 it("opens and closes the managed wait on acquisition and failure",async()=>{
  const edges:boolean[]=[],off=onScriptProcessWaitEdgeV1(waiting=>edges.push(waiting));
  try {
   let release!:()=>void; const pending=waitingCompilerChildLeaseV1(()=>new Promise<string>(resolve=>{release=()=>resolve("lease");}));
   expect(edges).toEqual([true]); release(); expect(await pending).toBe("lease"); expect(edges).toEqual([true,false]);
   const timeout=new Error("timeout"); await expect(waitingCompilerChildLeaseV1(()=>Promise.reject(timeout))).rejects.toBe(timeout);
   const aborted=new DOMException("aborted","AbortError"); await expect(waitingCompilerChildLeaseV1(()=>Promise.reject(aborted))).rejects.toBe(aborted);
   expect(edges).toEqual([true,false,true,false,true,false]);
  } finally {off();}
 });
 it("does not classify a tree with an active sibling as fully waiting",()=>{
  const children=new Map([[1,[2,3]]]);
  expect(hostTreeWaitsV1(children,1,new Map([[2,100]]))).toBe(0);
  expect(hostTreeWaitsV1(children,1,new Map([[2,100],[3,120]]))).toBeGreaterThan(0);
 });
});
