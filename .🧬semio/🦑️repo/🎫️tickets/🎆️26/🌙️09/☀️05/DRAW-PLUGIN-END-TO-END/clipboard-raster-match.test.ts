import {expect,test} from "bun:test";
import isEqual from "lodash/isEqual.js";
import law from "./clipboard-raster-match-law.json";
test("raster membership requires the entire reference",()=>{for(const row of law.cases){const expected=law.roots.some(root=>isEqual(root,{byte:row.byte,size:row.size,pages:row.pages}));expect(expected).toBe(row.accepted)}});
