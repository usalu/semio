/** ⏳️ Contract: a slicer lets the event loop run once a stretch of work reaches its budget (counted on an injected clock, so the test needs no stopwatch), and a pin of 300 000 digests is validated, deduplicated, ordered and written in such slices into the same file a plain sort would give. */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casPinDirectoryV1,pinCasV1,readCasPinsV1} from "../../📌️pins/🟦️.ts";
import {createCasSlicerV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hex=(text:string)=>createHash("sha256").update(text).digest("hex");

test("a slicer yields exactly when the budget of its clock is spent, never earlier and never later than one check interval after",async()=>{
 let ticks=0,yields=0;
 const slicer=createCasSlicerV1(10,{every:4,now:()=>ticks,yieldTurn:async()=>{yields++;}});
 let longest=0,since=0;
 for(let unit=0;unit<1000;unit++){ticks++;since++;const turn=slicer.turn();if(turn!==undefined){longest=Math.max(longest,since);await turn;since=0;}}
 expect(yields).toBe(slicer.turns());
 expect(yields,"1000 units at 10 per slice, checked every 4 calls").toBeGreaterThanOrEqual(80);expect(yields).toBeLessThanOrEqual(100);
 expect(longest,"a slice is the budget plus at most one check interval").toBeLessThanOrEqual(10+4);
 expect(slicer.longestMilliseconds()).toBeLessThanOrEqual(10+4);
});

test("300 000 digests pin in slices as the plain sorted unique set, with duplicates collapsed, and an invalid digest is refused before anything is written",async()=>{
 const root=mkdtempSync(join(tmpdir(),"slice-pins-"));scratch.push(root);
 let ticks=0;const slicer=createCasSlicerV1(50,{every:8,now:()=>++ticks}),digests:string[]=[];
 for(let at=0;at<150_000;at++)digests.push(hex(`d-${at}`),hex(`d-${at%1000}`));
 await pinCasV1(root,{leaseMaxMs:3600000},"holder-a",digests,600000,1000,process.pid,slicer);
 const written=JSON.parse(readFileSync(join(casPinDirectoryV1(root),"holder-a.json"),"utf8")) as {digests:string[];holder:string;expiresAtMs:number};
 expect(written.digests).toEqual([...new Set(digests)].sort());
 expect(written.holder).toBe("holder-a");expect(written.expiresAtMs).toBe(601000);
 expect(slicer.turns(),"the validation, the buckets and the ordering all yielded").toBeGreaterThan(300_000/(50*8)-50);
 expect(slicer.longestMilliseconds()).toBeLessThanOrEqual(50+2);
 expect((await readCasPinsV1(root,2000)).size).toBe(new Set(digests).size);
 await expect(pinCasV1(root,{leaseMaxMs:3600000},"holder-b",[hex("x"),"not-a-digest"],600000,1000)).rejects.toThrow("Valid digest required");
 await pinCasV1(root,{leaseMaxMs:3600000},"holder-c",[],600000,1000);
 expect(JSON.parse(readFileSync(join(casPinDirectoryV1(root),"holder-c.json"),"utf8")).digests).toEqual([]);
},60000);
