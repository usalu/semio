/** 🌐 Checks a native solid in both mounted preview entry points. */
import {test} from "bun:test";
import {resolve} from "node:path";
import {makePlanarLineFixture} from "./ifc-planar-line-fixture.ts";
import {checkPlanarBrowserPreview} from "./ifc-planar-browser-proof.ts";

test("authored infinite line edges render in native type and placed views and export unchanged",async()=>{
 await checkPlanarBrowserPreview(resolve(import.meta.dirname,"🗑️generated/line-solid-auth"),"be5f732cf44781416f13c4498d7a19e9bdef60aaa7e668958cdabb8e87847034","line-shell.ifc",Buffer.from(await makePlanarLineFixture()));
},65000);
