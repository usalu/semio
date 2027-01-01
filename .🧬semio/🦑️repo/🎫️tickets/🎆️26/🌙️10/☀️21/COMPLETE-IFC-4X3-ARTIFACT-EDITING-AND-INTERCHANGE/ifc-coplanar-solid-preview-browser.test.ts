/** 🌐 Checks the closed coplanar split in native type and occurrence previews. */
import {test} from "bun:test";
import {resolve} from "node:path";
import {makeCoplanarSolidFixture} from "./ifc-coplanar-solid-fixture.ts";
import {checkPlanarBrowserPreview} from "./ifc-planar-browser-proof.ts";

test("coplanar authored faces render through both IFC preview routes and export unchanged",async()=>{
 const candidate=resolve(process.env.IFC_POC_TEST_DIR??"");
 const pin=process.env.IFC_POC_TEST_MANIFEST??"";
 await checkPlanarBrowserPreview(candidate,pin,"coplanar-shell.ifc",Buffer.from(await makeCoplanarSolidFixture()));
},65000);
