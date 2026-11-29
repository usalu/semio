/** 🫀️ Contract: the work counter of a process only grows, every copy of the module shares it, and the sampler turns it into beats until it is stopped; a failing sink never stops the work. */
import {expect,test} from "bun:test";
import {inferenceWorkV1,noteInferenceWorkV1,startWorkBeatV1} from "../🟨️.mjs";

test("the counter grows by one per unit of work and is shared by a second copy of the module",async()=>{
 const before=inferenceWorkV1();noteInferenceWorkV1();noteInferenceWorkV1();
 expect(inferenceWorkV1()).toBe(before+2);
 const specifier="../🟨️.mjs?second-copy",copy=await import(specifier) as typeof import("../🟨️.mjs");
 copy.noteInferenceWorkV1();expect(inferenceWorkV1()).toBe(before+3);expect(copy.inferenceWorkV1()).toBe(before+3);
});

test("the sampler emits the counter on every tick until it is stopped and survives a failing sink",()=>{
 const ticks:{run:()=>void;milliseconds:number}[]=[],beats:number[]=[],stopped:unknown[]=[];let value=4,failing=false;
 const stop=startWorkBeatV1({milliseconds:5000,read:()=>value,emit:event=>{if(failing)throw Error("sink");beats.push(event.beats);},timer:(run,milliseconds)=>{ticks.push({run,milliseconds});return{unref(){}};},stop:handle=>stopped.push(handle)});
 expect(ticks.map(tick=>tick.milliseconds)).toEqual([5000]);
 ticks[0]!.run();value=9;ticks[0]!.run();ticks[0]!.run();failing=true;value=12;expect(()=>ticks[0]!.run()).not.toThrow();
 expect(beats).toEqual([4,9,9]);
 expect(stopped).toEqual([]);stop();expect(stopped.length).toBe(1);
});
