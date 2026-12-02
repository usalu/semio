import { expect, test } from "bun:test";
import { correctCapturedTessellation } from "./tessellation-wire-control.mjs";

const request = '{"handle":"hex","tolerance":0.05,"nodeHash":18446744073709551615,"budget":24,"wallMicros":6000,"windowId":"procedural-preview","windowKindId":"procedural-preview"}';
const corrected = '{"handle":"hex","tolerance":0.05,"nodeHash":18446744073709551615,"windowId":"procedural-preview","windowKindId":"procedural-preview"}';

test("corrects the captured sender without rounding its node hash", () => {
  expect(correctCapturedTessellation("flow-extension-brep", "tessellate", request)).toBe(corrected);
});

test("leaves other extensions and already correct requests unchanged", () => {
  expect(correctCapturedTessellation("flow-extension-math", "tessellate", request)).toBe(request);
  expect(correctCapturedTessellation("flow-extension-brep", "evaluate", request)).toBe(request);
  expect(correctCapturedTessellation("flow-extension-brep", "tessellate", corrected)).toBe(corrected);
  const extra = request.replace('"budget":', '"extra":0,"budget":');
  expect(correctCapturedTessellation("flow-extension-brep", "tessellate", extra)).toBe(extra);
});
