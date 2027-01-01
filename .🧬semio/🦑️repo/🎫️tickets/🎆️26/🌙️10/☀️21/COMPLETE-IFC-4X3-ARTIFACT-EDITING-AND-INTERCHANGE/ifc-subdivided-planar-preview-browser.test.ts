/** 🌐 Checks a native solid in both mounted preview entry points. */
import {test} from "bun:test";
import {resolve} from "node:path";
import {makeSubdividedPlanarFixture} from "./ifc-subdivided-planar-fixture.ts";
import {checkPlanarBrowserPreview} from "./ifc-planar-browser-proof.ts";

test("subdivided shared native edges render in native type and placed views and export unchanged",async()=>{
 await checkPlanarBrowserPreview(resolve(import.meta.dirname,"🗑️generated/subd-solid-auth"),"d2d441db97c97f5901ddbd699e97ce4739241c8902ac688748ee71896f54d2c1","split-edge-shell.ifc",Buffer.from(await makeSubdividedPlanarFixture()));
},65000);
