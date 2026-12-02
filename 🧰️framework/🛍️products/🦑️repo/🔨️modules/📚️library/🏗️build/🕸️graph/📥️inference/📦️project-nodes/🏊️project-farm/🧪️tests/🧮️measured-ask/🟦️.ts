/** 📏️ Contract: a farm child is booked at what children measurably hold, not at the declared worst case.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {askWorkerMegabytesV1,rememberResidentMegabytesV1,rememberedResidentMegabytesV1} from "../../🟨️.mjs";

test("the declared size stands until three children reported",()=>{
 expect(askWorkerMegabytesV1(1536,[])).toBe(1536);
 expect(askWorkerMegabytesV1(1536,[500,600])).toBe(1536);
});

test("then the 75th percentile plus 15 percent, between 768 MB and the declared size",()=>{
 expect(askWorkerMegabytesV1(1536,[900,1000,1100,1200])).toBe(Math.ceil(1100*1.15));
 expect(askWorkerMegabytesV1(1536,[100,120,140])).toBe(768);
 expect(askWorkerMegabytesV1(1536,[2000,2500,3000])).toBe(1536);
 expect(askWorkerMegabytesV1(1536,[NaN,0,-5,900,950,1000])).toBe(Math.ceil(1000*1.15));
});

test("what children held is remembered across waves, so the first child of the next wave is booked by it",()=>{
 const history=new Map<string,number>();
 expect(askWorkerMegabytesV1(1536,rememberedResidentMegabytesV1(history))).toBe(1536);
 for(const [name,megabytes] of [["a",420],["b",510],["c",640],["d",0],["e",Number.NaN]] as const)rememberResidentMegabytesV1(name,megabytes,history);
 expect(rememberedResidentMegabytesV1(history)).toEqual([420,510,640]);
 expect(askWorkerMegabytesV1(1536,rememberedResidentMegabytesV1(history))).toBe(768);
 rememberResidentMegabytesV1("a",900,history);rememberResidentMegabytesV1("b",1000,history);
 expect(rememberedResidentMegabytesV1(history)).toEqual([640,900,1000]);
 expect(askWorkerMegabytesV1(1536,rememberedResidentMegabytesV1(history))).toBe(Math.ceil(1000*1.15));
});

test("the memory of the oldest owner is forgotten beyond 256 owners",()=>{
 const history=new Map<string,number>();
 for(let index=0;index<300;index++)rememberResidentMegabytesV1("o"+index,100+index,history);
 expect(history.size).toBe(256);expect(history.has("o0")).toBe(false);expect(history.has("o299")).toBe(true);
});
