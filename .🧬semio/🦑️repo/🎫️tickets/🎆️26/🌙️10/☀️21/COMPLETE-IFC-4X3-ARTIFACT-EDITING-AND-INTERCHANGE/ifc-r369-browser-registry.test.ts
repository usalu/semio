/** 🧪 Checks the separate R369 coverage partition and pinned source closure. */
import {expect,test} from "bun:test";
import {basename} from "node:path";
import {r366BrowserFiles} from "./ifc-r366-browser-sweep";
import {r369BrowserFiles,r369BrowserFingerprint,r369BrowserSlices} from "./ifc-r369-browser-sweep";
test("R369 retains the frozen R366 cases and uses two isolated package-specific slices",async()=>{
 expect(r369BrowserFiles.length).toBe(406);expect(r369BrowserSlices.length).toBe(16);
 expect(r369BrowserSlices.slice(0,14).flat()).toEqual(r366BrowserFiles);
 expect(r369BrowserSlices.slice(14).map(files=>files.map(file=>basename(file)))).toEqual([["ifc-r368-normal-open-browser.test.ts"],["ifc-texture-owned-preview-browser.test.ts"]]);
 expect(await r369BrowserFingerprint()).toBe("64b887563fedc189e73e97cb75efdd4d7f044bab68f94c53fb7083fe533345de");
});
