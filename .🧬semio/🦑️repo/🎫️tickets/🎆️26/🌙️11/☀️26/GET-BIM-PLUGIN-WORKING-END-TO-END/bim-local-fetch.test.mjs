import {test} from "node:test";
import assert from "node:assert/strict";
import {mkdtemp,writeFile,rm,symlink} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const {localGuestFetchV1} = await import(pathToFileURL(join(process.cwd(),"🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️node/📥️fetch.mjs")).href);

test("only exact retained receipt and core paths are served",async()=>{
 const base=await mkdtemp(join(import.meta.dirname,"🗑️generated/guest-fetch-"));try{
  await writeFile(join(base,"🧾️receipt.json"),"{}");await writeFile(join(base,"semio_hub_bim_component.core.wasm"),"core");
  const fetch=localGuestFetchV1(base);const core=await fetch(pathToFileURL(join(base,"semio_hub_bim_component.core.wasm")));assert.equal(core.headers.get("content-type"),"application/wasm");assert.equal(await core.text(),"core");
  assert.equal(await (await fetch(pathToFileURL(join(base,"🧾️receipt.json")))).text(),"{}");
  await assert.rejects(fetch(pathToFileURL(join(base,"other"))));await assert.rejects(fetch("https://example.test/"));
  await symlink(join(base,"🧾️receipt.json"),join(base,"semio_hub_bim_component.core2.wasm"));await assert.rejects(fetch(pathToFileURL(join(base,"semio_hub_bim_component.core2.wasm"))));
 }finally{await rm(base,{recursive:true,force:true});}
});
