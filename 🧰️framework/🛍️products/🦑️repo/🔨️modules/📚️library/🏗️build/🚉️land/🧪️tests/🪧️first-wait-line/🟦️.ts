/** 🪧️ Contract: the land gate keeps the first concrete wait line of a capacity wait as its reason, however many wait lines follow, and forgets it when the grant is admitted.
 * @see ../../🔬️gates/🟦️.ts */
import {expect,test} from "bun:test";
import {landTapWaitsV1} from "../../🔬️gates/🟦️.ts";

const rule={deadlineMilliseconds:120000,progressMilliseconds:30000,offloadAfterMilliseconds:45000,waiting:["[capacity] waiting","[capacity] wartet seit"],repeated:["nothing changed since the last line","seit der letzten Zeile unverändert"],admitted:["[capacity] admitted","[capacity] zugelassen"]};

test("the first wait line stays the reason while later wait lines only keep the wait alive, and an admission ends the wait",()=>{
 let clock=1000;const tap=landTapWaitsV1(rule,()=>clock);
 try{
  expect(tap.waiting()).toBeUndefined();
  process.stderr.write("[capacity] waiting 5s for run: memory pressure is critical (need 8000 MB)\n");
  clock=61000;
  process.stderr.write("[capacity] waiting 65s for run: not enough free memory, nothing changed since the last line\n");
  expect(tap.waiting()).toEqual({since:1000,line:"[capacity] waiting 5s for run: memory pressure is critical (need 8000 MB)"});
  process.stderr.write("[capacity] admitted run: 1 job(s), 8000 MB reserved\n");
  expect(tap.waiting()).toBeUndefined();
  clock=70000;
  process.stderr.write("[capacity] waiting 1s for run: the machine has too many open files\n");
  expect(tap.waiting()).toEqual({since:70000,line:"[capacity] waiting 1s for run: the machine has too many open files"});
 }finally{tap.release();}
});
