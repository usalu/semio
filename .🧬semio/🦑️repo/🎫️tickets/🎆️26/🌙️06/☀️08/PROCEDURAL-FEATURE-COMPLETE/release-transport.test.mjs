import { test } from "bun:test";
import assert from "node:assert/strict";
import { mkdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { webcrypto } from "node:crypto";
import fixtureData from "./release-transport-fixture.json" with { type: "json" };
import { verifyReleasePackage, compareReleaseDestination } from "./verify-release-transport.mjs";

const root = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated/release-verifier-fixture");
const sha = async bytes => Buffer.from(await webcrypto.subtle.digest("SHA-256", bytes)).toString("hex");
const bytes = s => new TextEncoder().encode(s);
const bridge = factory => `bridge ${factory}`, shard = () => "worker";
const paths = ["index.html", "p/a/🔣️.json", "p/a/a_component.js", "p/a/a.core.wasm", "p/a/🌉️bridge.js", "p/b/🔣️.json", "p/b/b_component.js", "p/b/b.core.wasm.gz.bin", "p/b/🌉️bridge.js", "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js"];
async function put(site, path, text) { const file=join(site,path); await mkdir(join(file,".."),{recursive:true}); await writeFile(file,text); }
async function fixture(site) {
  await mkdir(site,{recursive:true});
  for (const p of paths) await put(site,p,p.endsWith("🔣️.json") ? JSON.stringify({executionProtocol:{appChannelVersion:fixtureData.channel}}) : p.endsWith("🌉️bridge.js") ? bridge(p.includes("/a/")?"a_component":"b_component") : p.endsWith("shard-worker.js") ? shard() : p);
  const files=[]; for (const path of paths) files.push({path,bytes:(await readFile(join(site,path))).length});
  const digest=[]; for (const {path} of [...files].sort((a,b)=>a.path<b.path?-1:1)) digest.push(`${path}\0${await sha(await readFile(join(site,path)))}\n`);
  const listing={schemaVersion:1,appChannel:fixtureData.channel,components:[{id:"a",directory:"p/a"},{id:"b",directory:"p/b"}],files,build:(await sha(bytes(digest.join("")))).slice(0,16)};
  await put(site,"🔣️site.json",JSON.stringify(listing));
  return listing;
}
async function reseal(site, listing) {
  const lines=[];
  for(const {path} of [...listing.files].sort((a,b)=>a.path<b.path?-1:1)) lines.push(`${path}\0${await sha(await readFile(join(site,path)))}\n`);
  await put(site,"🔣️site.json",JSON.stringify({...listing,build:(await sha(bytes(lines.join("")))).slice(0,16)}));
}
const options = site => ({site,channel:fixtureData.channel,roster:fixtureData.roster,bridgeSource:bridge,shardSource:shard});
test("release transport accepts independent digest and exact subpath; rejects tampering", async () => {
  await rm(root,{recursive:true,force:true});
  try {
    const site=join(root,"package"), dest=join(root,"subpath"), listing=await fixture(site); await fixture(dest);
    const verified=await verifyReleasePackage(options(site));
    assert.equal(verified.build,listing.build); await compareReleaseDestination(site,dest,verified);
    for(const {path,text:bad} of fixtureData.tampering) {
      const original=await readFile(join(site,path)); assert.equal(original.length,bad.length); await put(site,path,bad); await reseal(site,listing); await assert.rejects(verifyReleasePackage(options(site))); await put(site,path,original); await reseal(site,listing);
    }
    await put(dest,"index.html","changed"); await assert.rejects(compareReleaseDestination(site,dest,verified)); await put(dest,"index.html","index.html");
    await put(site,"extra","x"); await assert.rejects(verifyReleasePackage(options(site))); await rm(join(site,"extra"));
    await symlink("index.html",join(site,"link")); await assert.rejects(verifyReleasePackage(options(site))); await rm(join(site,"link"));
    const manifest=join(site,"🔣️site.json");
    for(const bad of [{...listing,trial:true},{...listing,appChannel:30},{...listing,components:listing.components.slice(0,1)},{...listing,files:[...listing.files,{path:"../escape",bytes:1}]},{...listing,build:"0".repeat(16)}]) {
      await writeFile(manifest,JSON.stringify(bad)); await assert.rejects(verifyReleasePackage(options(site)));
    }
    await writeFile(manifest,JSON.stringify(listing)); await assert.rejects(verifyReleasePackage({...options(site),roster:["a"]}));
    await rm(join(site,"p/a/a.core.wasm")); await assert.rejects(verifyReleasePackage(options(site)));
  } finally { await rm(root,{recursive:true,force:true}); }
});
