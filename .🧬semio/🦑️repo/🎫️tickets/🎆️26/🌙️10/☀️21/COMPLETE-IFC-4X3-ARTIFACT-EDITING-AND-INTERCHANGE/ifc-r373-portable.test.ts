/** 🧪 Verifies the release source boundary and authenticated ordinary package. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {portableRepeatViewport} from "./ifc-r373-portable.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const candidate=resolve(import.meta.dirname,"🗑️generated/repeat-portable-auth");
const pin="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";

test("the R373 plan has only local viewport source and reproduces the authenticated package",async()=>{
 const {installed}=captureInstalledR372(),{updates,plan}=portableRepeatViewport(installed);
 const manifest=JSON.stringify({version:1,scope:"ifc-standalone-repeat-viewport",files:plan},null,2)+"\n";
 expect(new Bun.CryptoHasher("sha256").update(manifest).digest("hex")).toBe("7ac5325b0883d96d129c37ec11e622196b44a673492f73ce2018eb2e7fd82d44");
 expect(plan.filter(row=>row.before).map(row=>row.file.split("/").at(-1))).toEqual(["app.ts","render.ts","texture.ts"]);
 expect(plan.filter(row=>!row.before)).toHaveLength(9);
 for(const [path,source] of updates){
  expect(Buffer.byteLength(path)).toBeLessThanOrEqual(256);
  expect(source).not.toContain("🎫️tickets");
 }
 const qualified=await readPinnedStandaloneIfcSite(candidate,pin);
 const browser=await readPinnedStandaloneIfcSite(resolve(import.meta.dirname,"🗑️generated/repeat-cpu4-auth"),pin);
 expect(qualified).toEqual(browser);
});
