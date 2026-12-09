import {test,expect} from "bun:test";
import {measuredPeaksV1,predictPeakBytesV1} from "../🟦️.ts";
const mib=1048576,cold={kloc:0,component:null};
test("a newer measurement replaces an outlier peak and a lone sample still counts",()=>{
 expect(measuredPeaksV1([2078*mib,700*mib])).toEqual([700*mib]);
 expect(measuredPeaksV1([700*mib,900*mib])).toEqual([700*mib,900*mib]);
 expect(predictPeakBytesV1([2078*mib,700*mib],cold)).toBe(predictPeakBytesV1([700*mib],cold));
 expect(predictPeakBytesV1([2078*mib],cold)).toBeGreaterThan(2048*mib);
});
