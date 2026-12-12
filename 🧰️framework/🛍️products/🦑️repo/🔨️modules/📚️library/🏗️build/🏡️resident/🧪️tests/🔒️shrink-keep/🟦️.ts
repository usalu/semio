import {expect,test} from "bun:test";
import {sliceShrinkKeepV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";

test("an idle watch never cuts the reservation below the peak the scope measured before",()=>{
  expect(sliceShrinkKeepV1({keepMegabytes:1536,learnedPeakMegabytes:7000,grantedMegabytes:8076,minimumGivenMegabytes:512})).toBe(7000);
  expect(sliceShrinkKeepV1({keepMegabytes:1536,learnedPeakMegabytes:7800,grantedMegabytes:8076,minimumGivenMegabytes:512})).toBeUndefined();
});

test("a scope with no learned peak is cut as the watch proposed (the booking was a guess)",()=>{
  expect(sliceShrinkKeepV1({keepMegabytes:1536,learnedPeakMegabytes:0,grantedMegabytes:8076,minimumGivenMegabytes:512})).toBe(1536);
  expect(sliceShrinkKeepV1({keepMegabytes:1536,grantedMegabytes:8076,minimumGivenMegabytes:512})).toBe(1536);
  expect(sliceShrinkKeepV1({keepMegabytes:1536,learnedPeakMegabytes:Number.NaN,grantedMegabytes:8076})).toBe(1536);
});

test("a cut that gives back less than the minimum is no cut",()=>{
  expect(sliceShrinkKeepV1({keepMegabytes:7700,grantedMegabytes:8000,minimumGivenMegabytes:512})).toBeUndefined();
});

test("the learned peak is capped at what the host can ever book a slice at",()=>{
  expect(sliceShrinkKeepV1({keepMegabytes:1536,learnedPeakMegabytes:20000,capMegabytes:8813,grantedMegabytes:8900,minimumGivenMegabytes:200})).toBeUndefined();
  expect(sliceShrinkKeepV1({keepMegabytes:1536,learnedPeakMegabytes:20000,capMegabytes:8813,grantedMegabytes:9500,minimumGivenMegabytes:100})).toBe(8813);
});

test("the learned peak holds the grant only during the prelude window",()=>{
  const common={keepMegabytes:3500,learnedPeakMegabytes:6563,capMegabytes:8813,grantedMegabytes:7546,minimumGivenMegabytes:512,preludeMilliseconds:600000};
  expect(sliceShrinkKeepV1({...common,elapsedMilliseconds:599999})).toBe(6563);
  expect(sliceShrinkKeepV1({...common,elapsedMilliseconds:600000})).toBe(3500);
});

test("a long quiet tail hands the memory back: 76 minutes at 3 GB shrink 7546 MB to the observed need",()=>{
  const granted=7546,keep=sliceShrinkKeepV1({keepMegabytes:Math.ceil(3000*1.15),learnedPeakMegabytes:6563,capMegabytes:8813,grantedMegabytes:granted,minimumGivenMegabytes:512,elapsedMilliseconds:76*60000,preludeMilliseconds:600000});
  expect(keep).toBe(3450);
  expect(granted-(keep as number)).toBeGreaterThan(4000);
});
