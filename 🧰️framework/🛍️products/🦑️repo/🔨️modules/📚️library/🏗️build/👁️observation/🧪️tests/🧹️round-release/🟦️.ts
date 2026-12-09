/** 🧹️ Contract: the tables keyed by an observation round hold nothing for a round that ended, even while a pending async context keeps the round object itself alive; a nested round never releases its parent. */
import{expect,test}from"bun:test";
import{createRoundTableV1,observationRoundV1,withObservationRoundV1}from"../../🟨️.mjs";

const table=createRoundTableV1<{answers:number[]}>();
const fill=()=>{const round=observationRoundV1() as object;table.set(round,{answers:[1,2,3]});return round;};

test("a synchronous round releases its table entries when it ends",()=>{
 const round=withObservationRoundV1(fill);
 expect(table.has(round)).toBe(false);
});

test("an asynchronous round releases its table entries once it settles, not before",async()=>{
 let seen:object|undefined,during=false;
 const round=await withObservationRoundV1(async()=>{seen=fill();await Promise.resolve();during=table.has(seen);return seen;});
 expect(during).toBe(true);expect(table.has(round)).toBe(false);
});

test("a round that throws still releases its table entries",()=>{
 let seen:object|undefined;
 expect(()=>withObservationRoundV1(()=>{seen=fill();throw new Error("boom");})).toThrow("boom");
 expect(table.has(seen!)).toBe(false);
});

test("a nested round shares the parent round and leaves its entries to the parent",()=>{
 withObservationRoundV1(()=>{
  const outer=fill();
  withObservationRoundV1(()=>{expect(observationRoundV1()).toBe(outer);});
  expect(table.has(outer)).toBe(true);
 });
});
