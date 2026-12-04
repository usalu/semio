import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {landOverlayMarkerV1} from "../../🟦️.ts";
import {landOverlaySlotNamesV1,landPickOverlaySlotV1,landTakeOverlaySlotV1,readLandOverlaySlotPolicyV1} from "../🟦️.ts";

const scratch=(body:(directory:string)=>void)=>()=>{const directory=mkdtempSync(join(tmpdir(),"land-slots-"));try{body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const limits=readLandOverlaySlotPolicyV1();

test("the slot a run takes equals the independent python brute force over all 64 free, busy, warm and cold combinations",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️slot-pick.py")],{encoding:"utf8"}),cases=JSON.parse(run.stdout) as {states:{name:string;busy:boolean;warm:boolean}[];pick:string|null}[];
 expect(cases.length).toBe(64);
 for(const row of cases)expect(landPickOverlaySlotV1(row.states)??null).toBe(row.pick);
});

test("the policy is valid, a bad count or prefix is refused and the names follow the count",()=>{
 expect(landOverlaySlotNamesV1({version:1,count:3,prefix:"warm"})).toEqual(["warm-0","warm-1","warm-2"]);
 expect(()=>readLandOverlaySlotPolicyV1({version:1,count:0,prefix:"warm"})).toThrow();
 expect(()=>readLandOverlaySlotPolicyV1({version:1,count:2,prefix:"../x"})).toThrow();
 expect(limits.count).toBeGreaterThanOrEqual(2);
});

test("two runs hold two different slots, a third finds the pool full, and a release gives the slot back",scratch(base=>{
 const live=new Set([1001,1002]),ports=(pid:number)=>({alive:(other:number)=>live.has(other),pid}),pool={version:1 as const,count:2,prefix:"warm"};
 const first=landTakeOverlaySlotV1(base,ports(1001),pool),second=landTakeOverlaySlotV1(base,ports(1002),pool);
 expect(first.overlay).not.toBe(second.overlay);
 expect(()=>landTakeOverlaySlotV1(base,ports(1003),pool)).toThrow();
 first.release();
 expect(landTakeOverlaySlotV1(base,ports(1003),pool).overlay).toBe(first.overlay);
}));

test("a slot whose lock names a dead process is taken over, and a warm slot is preferred to a cold one",scratch(base=>{
 const pool={version:1 as const,count:2,prefix:"warm"};
 mkdirSync(join(base,"warm-0.lock"));writeFileSync(join(base,"warm-0.lock","pid"),"4242");
 mkdirSync(join(base,"warm-1"));writeFileSync(join(base,"warm-1",landOverlayMarkerV1),"1\n");
 const taken=landTakeOverlaySlotV1(base,{alive:()=>false,pid:1},pool);
 expect(taken.overlay).toBe(join(base,"warm-1"));
 taken.release();
 expect(readdirSync(base).filter(name=>name.endsWith(".lock"))).toEqual([]);
 const again=landTakeOverlaySlotV1(base,{alive:()=>false,pid:1},pool);
 expect(existsSync(join(base,"warm-0.lock"))).toBe(false);
 expect(again.overlay).toBe(join(base,"warm-1"));
}));
