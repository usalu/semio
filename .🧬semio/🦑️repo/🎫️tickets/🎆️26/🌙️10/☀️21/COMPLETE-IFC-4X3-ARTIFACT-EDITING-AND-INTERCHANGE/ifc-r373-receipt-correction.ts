/** 🔍 Binds both exact browser corrections to the R373 package and retained intents. */
import assert from "node:assert/strict";
import {basename,resolve} from "node:path";
import {r373Auth,r373Pin,r373Registry} from "./ifc-r373-release-evidence.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const corrections=[
 {name:"ifc-r373-signed-browser.test.ts",slice:16,digest:"79d40a3aadb0de0effe2baf695a55dc21641b5ac26fd8dde1300ca9aea725c8f"},
 {name:"ifc-r373-quarter-turn-browser.test.ts",slice:21,digest:"c34ec96c4776c193770eceb0b84527adb891b73c7abbba7669144aa09487acc4"},
];
for(const {name,slice,digest} of corrections){
 const file=resolve(import.meta.dirname,name);
 const verify=async()=>{
  assert.equal(new Bun.CryptoHasher("sha256").update(await Bun.file(file).arrayBuffer()).digest("hex"),digest);
  assert.equal((await readPinnedStandaloneIfcSite(r373Auth,r373Pin)).size,10);
 };
 await verify();
 const run=Bun.spawn(["repo","tools","exec","--light","bun","--","test",file],{stdin:"inherit",stdout:"inherit",stderr:"inherit"});
 assert.equal(await run.exited,0);
 await verify();
 console.log(JSON.stringify({correction:basename(file),slice,pin:r373Pin,registry:r373Registry}));
}
