/** 🖥️ Runs the exact indexed IFC texture candidate and isolated mixed-wrap raster proof. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const home=import.meta.dirname,site=resolve(home,"🗑️generated/r371b-auth");
const pin="d6244cfcf64412902859872414c5585f2a51511d50d39fde3ef907c3755b5df7";
assert.equal((await readPinnedStandaloneIfcSite(site,pin)).size,10);
async function run(args:string[],env=process.env){
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{env,stdin:"inherit",stdout:"inherit",stderr:"inherit"});
 return child.exited;
}
const indexed=await run(["test",resolve(home,"ifc-texture-pn-browser.test.ts")],{...process.env,IFC_POC_TEST_DIR:site,IFC_POC_TEST_MANIFEST:pin});
const mixed=await run([resolve(home,"ifc-texture-mixed-canvas-browser.ts"),"--cached","--language=en"]);
const rotated=await run(["test",resolve(home,"ifc-texture-quarter-turn-browser.test.ts")]);
const rasterSite=resolve(home,"🗑️generated/raster-frame-auth");
const rasterPin="9e0b27dca0a2c7773609b19d3658282100bae9c219621ad879659f5c2cd684fc";
const raster=await run(["test",resolve(home,"ifc-texture-raster-frame-browser.test.ts")],
 { ...process.env,IFC_POC_TEST_DIR:rasterSite,IFC_POC_TEST_MANIFEST:rasterPin });
assert.equal((await readPinnedStandaloneIfcSite(site,pin)).size,10);
const boxSite=resolve(home,"🗑️generated/box-panel-auth");
const boxPin="ccab8b12ed43cc89f0fe3b50c73f4d38aa06c31f651663cc3bbb6ca4c472e1a9";
const box=await run(["test",resolve(home,"ifc-authored-box-app-browser.test.ts")],
 { ...process.env,IFC_POC_TEST_DIR:boxSite,IFC_POC_TEST_MANIFEST:boxPin });
console.log(JSON.stringify({pin,indexed,mixed,rotated,raster,box}));
process.exitCode=indexed||mixed||rotated||raster||box?1:0;
