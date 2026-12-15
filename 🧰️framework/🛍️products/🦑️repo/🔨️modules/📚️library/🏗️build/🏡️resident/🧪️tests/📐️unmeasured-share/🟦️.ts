/** 📐️ Contract: a load never measured and of unknown size books its prior (the closure estimate or the configured guess) raised to the host floor and never beyond the share of the measured available memory beyond the plan reserve, so a first read never books what the machine cannot give; unknown available memory books the prior at least at the floor. The live first read of 2026-12-10 (18827 MB available, 4096 MB reserve, 75 % share) books the 2048 MB guess: the cap is 11048 MB and does not raise it. Oracle: the arithmetic of the vector.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs
 * @see ../../🧬️schema/🔣️.json `sliceHostElasticity` */
import{expect,test}from"bun:test";
import{sliceUnmeasuredBookingV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";
import{HOST_POLICY_V1}from"../../📨️protocol/🎚️policy/🟨️.mjs";

const{hostFloorMegabytes:floor,hostShareBasisPoints:share,unmeasuredMegabytes:guess}=HOST_POLICY_V1.sliceHostElasticity as {hostFloorMegabytes:number;hostShareBasisPoints:number;unmeasuredMegabytes:number};
const book=(availableMegabytes:number|undefined,unmeasuredMegabytes=guess,reserveMegabytes=4096)=>sliceUnmeasuredBookingV1({unmeasuredMegabytes,availableMegabytes,floorMegabytes:floor,reserveMegabytes,shareBasisPoints:share});

test("the prior is capped at the share of what the host measurably has beyond the reserve",()=>{
 expect(book(18827)).toBe(guess);
 expect(book(6000)).toBe(Math.floor((6000-4096)*share/10000));
 expect(book(4096)).toBe(0);
 expect(book(1000)).toBe(0);
 expect(book(0)).toBe(0);
});

test("the prior is never booked below the host floor while the headroom allows it",()=>{
 expect(book(18827,512)).toBe(floor);
 expect(book(undefined,512)).toBe(floor);
});

test("unknown available memory books the prior",()=>{
 expect(book(undefined)).toBe(guess);
 expect(book(Number.NaN)).toBe(guess);
});
