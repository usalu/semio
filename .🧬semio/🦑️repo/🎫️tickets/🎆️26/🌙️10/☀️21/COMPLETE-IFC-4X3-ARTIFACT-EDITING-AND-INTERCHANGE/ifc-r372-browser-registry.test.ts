/** 🧾 Verifies the isolated R372 regression partition and inherited coverage. */
import {expect,test} from "bun:test";
import {r370BrowserFiles} from "./ifc-r370-browser-sweep.ts";
import {r372BrowserFiles,r372BrowserSlices,r372BrowserFingerprint} from "./ifc-r372-browser-sweep.ts";

test("the successor preserves all inherited tests and isolates six new cases",async()=>{
 expect(r372BrowserFiles.slice(0,r370BrowserFiles.length)).toEqual(r370BrowserFiles);
 expect(r372BrowserFiles).toHaveLength(414);
 expect(r372BrowserSlices).toHaveLength(24);
 expect(new Set(r372BrowserFiles).size).toBe(414);
 expect(r372BrowserSlices.slice(18).every(slice=>slice.length===1)).toBe(true);
 expect(await r372BrowserFingerprint()).toMatch(/^[a-f0-9]{64}$/u);
});
