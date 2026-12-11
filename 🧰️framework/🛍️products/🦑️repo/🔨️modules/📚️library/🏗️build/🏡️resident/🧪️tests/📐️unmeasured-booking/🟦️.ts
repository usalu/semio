/** 📐️ Contract: a load never measured and of unknown size books the larger of the configured guess and the share of the measured available memory beyond the plan reserve. The live first read of 2026-12-10 (18827 MB available, 4096 MB reserve, 75 % share) is offered 11048 MB (the elasticity maximum then caps it) instead of the 2048 MB guess that grew in seven stopped steps; unknown memory books the guess. Oracle: the arithmetic of the vector.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
import{expect,test}from"bun:test";
import{sliceUnmeasuredBookingV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";

const book=(availableMegabytes:number|undefined,unmeasuredMegabytes=2048,reserveMegabytes=4096,shareBasisPoints=7500)=>sliceUnmeasuredBookingV1({unmeasuredMegabytes,availableMegabytes,reserveMegabytes,shareBasisPoints});

test("the share of what the host measurably has beyond the reserve, never below the guess",()=>{
 expect(book(18827)).toBe(Math.floor((18827-4096)*7500/10000));
 expect(book(6000)).toBe(2048);
 expect(book(4096)).toBe(2048);
 expect(book(1000)).toBe(2048);
 expect(book(0)).toBe(2048);
});

test("unknown available memory books the guess",()=>{
 expect(book(undefined)).toBe(2048);
 expect(book(Number.NaN)).toBe(2048);
});
