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
