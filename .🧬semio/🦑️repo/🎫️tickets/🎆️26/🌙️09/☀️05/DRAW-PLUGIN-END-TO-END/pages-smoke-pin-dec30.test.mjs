import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { readFile } from "node:fs/promises";
import { sha256 } from "@noble/hashes/sha2.js";
import { navigatePagesReleaseV1, preflightPagesPinV1, verifyPagesBootPinV1, verifyPagesEntryV1 } from "./pages-smoke-pin-dec30.mjs";
const version="a".repeat(64),entry="assets/entry.js",origin="https://example.test/",manifest={schema:"semio.release/v1",kind:"release",version,entry};
test("preflight accepts only the pinned production release",async()=>{
 const run=body=>preflightPagesPinV1(origin,version,async()=>new Response(JSON.stringify(body)));
 assert.deepEqual(await run(manifest),{version,entry});
 await assert.rejects(run({...manifest,kind:"preview"}),/preflight.*semio-release.json.*production release/);
 await assert.rejects(run({...manifest,version:"b".repeat(64)}),/preflight.*semio-release.json.*version changed/);
});
test("browser boot must read the preflight identity without redirect",async()=>{
 const response=body=>({ok:()=>true,request:()=>({redirectedFrom:()=>null}),json:async()=>body});
 await verifyPagesBootPinV1(response(manifest),origin,{version,entry},"cold");
 await assert.rejects(verifyPagesBootPinV1(response({...manifest,entry:"assets/other.js"}),origin,{version,entry},"reload"),/reload.*semio-release.json.*entry changed/);
 await assert.rejects(verifyPagesBootPinV1(response({...manifest,version:"b".repeat(64)}),origin,{version,entry},"cold"),/cold.*semio-release.json.*version changed/);
 await assert.rejects(verifyPagesBootPinV1(response({...manifest,kind:"preview"}),origin,{version,entry},"cold"),/cold.*semio-release.json.*production release/);
 await assert.rejects(verifyPagesBootPinV1({...response(manifest),request:()=>({redirectedFrom:()=>({})})},origin,{version,entry},"cold"),/cold.*semio-release.json.*redirect/);
});

test("the browser must load the exact published entry bytes",async()=>{
 const body=Buffer.from("export default 42");
 const sha256=createHash("sha256").update(body).digest("hex");
 const updated={...manifest,files:[{path:entry,bytes:body.length,sha256}]};
 const response={ok:()=>true,url:()=>new URL(entry,origin).href,request:()=>({redirectedFrom:()=>null}),body:async()=>body};
 await verifyPagesEntryV1(response,origin,updated);
 await assert.rejects(verifyPagesEntryV1({...response,body:async()=>Buffer.from("export default 41")},origin,updated),/entry digest changed/);
 await assert.rejects(verifyPagesEntryV1({...response,body:async()=>Buffer.alloc(1)},origin,updated),/entry size changed/);
 await assert.rejects(verifyPagesEntryV1({...response,url:()=>new URL("assets/old.js",origin).href},origin,updated),/wrong entry URL/);
 await assert.rejects(verifyPagesEntryV1(response,origin,{...updated,files:[]}),/entry is not in the release inventory/);
 await assert.rejects(verifyPagesEntryV1({...response,request:()=>({redirectedFrom:()=>({})})},origin,updated),/redirect refused/);
});


test("trusted manifest bytes reject forged inventory and entry at preflight and browser boot",async()=>{
 const good=Buffer.from("export default 42"),bad=Buffer.from("export default 41");
 const file=bytes=>({path:entry,bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")});
 const authentic={...manifest,files:[file(good)]},forged={...manifest,files:[file(bad)]};
 const expected=createHash("sha256").update(JSON.stringify(authentic)).digest("hex");
 const fetcher=body=>async()=>new Response(JSON.stringify(body));
 const pin=await preflightPagesPinV1(origin,version,fetcher(authentic),{manifestSha256:expected});
 assert.equal(pin.manifestSha256,expected);
 await assert.rejects(preflightPagesPinV1(origin,version,fetcher(forged),{manifestSha256:expected}),/manifest digest changed/);
 const response=body=>({ok:()=>true,request:()=>({redirectedFrom:()=>null}),body:async()=>Buffer.from(JSON.stringify(body))});
 await verifyPagesBootPinV1(response(authentic),origin,pin,"cold");
 await assert.rejects(verifyPagesBootPinV1(response(forged),origin,pin,"cold"),/manifest digest changed/);
});


test("manifest identity agrees with independent SHA-256 on neutral vectors",async()=>{
 const fixture=JSON.parse(await readFile(new URL("./pages-manifest-pin-dec30.json",import.meta.url),"utf8"));
 for(const row of fixture.cases){
  const independent=Buffer.from(sha256(new TextEncoder().encode(row.manifest))).toString("hex");
  assert.equal(independent===fixture.sha256,row.accepted,row.id);
  const run=()=>preflightPagesPinV1(origin,version,async()=>new Response(row.manifest),{manifestSha256:fixture.sha256});
  if(row.accepted)await run();else await assert.rejects(run,/manifest digest changed/);
 }
});

test("each pinned browser navigation verifies the entry response as well as the manifest", async () => {
 const good = Buffer.from("export default 42"), bad = Buffer.from("export default 41");
 const body = Buffer.from(JSON.stringify({
  ...manifest, files: [{ path: entry, bytes: good.length, sha256: createHash("sha256").update(good).digest("hex") }],
 }));
 const pin = { version, entry, manifestSha256: createHash("sha256").update(body).digest("hex") };
 const navigation = { status: () => 200 };
 const browserPage = (bytes, entryStatus = 200) => {
  const waiters = [];
  const response = (path, data, status = 200) => ({
   url: () => new URL(path, origin).href, ok: () => status >= 200 && status < 300, status: () => status,
   body: async () => data, request: () => ({ redirectedFrom: () => null }),
  });
  return {
   waitForResponse(match) {
    return new Promise(resolve => waiters.push({ match, resolve }));
   },
   async goto(url, options) {
    assert.equal(url, origin);
    assert.equal(options.waitUntil, "domcontentloaded");
    assert.equal(waiters.length, 2, "both observers must be installed before navigation");
    for (const received of [response("assets/other.js", bad), response(entry, bytes, entryStatus), response("semio-release.json", body)]) {
     for (const waiter of waiters) if (waiter.match(received)) waiter.resolve(received);
    }
    return navigation;
   },
  };
 };
 for (const phase of ["cold", "reload"]) {
  const launched = await navigatePagesReleaseV1(browserPage(good), origin, pin, phase);
  assert.equal(launched.navigation, navigation);
  assert.deepEqual(launched.manifest, JSON.parse(body));
  await assert.rejects(navigatePagesReleaseV1(browserPage(bad), origin, pin, phase), new RegExp(phase + ".*entry digest changed"));
  await assert.rejects(navigatePagesReleaseV1(browserPage(good, 503), origin, pin, phase), new RegExp(phase + ".*entry returned HTTP 503"));
 }
});

test("an explicitly pinned preview is admissible only as the loopback upgrade baseline", async () => {
 const fixture = JSON.parse(await readFile(new URL("./draw-preview-upgrade-pins-dec30.json", import.meta.url), "utf8"));
 for (const row of fixture) {
  const shape = { ...manifest, entry: row.entry ?? entry };
  const served = JSON.stringify({ ...shape, kind: row.kind });
  const expected = JSON.stringify({ ...shape, kind: row.pinnedKind });
  const digest = Buffer.from(sha256(new TextEncoder().encode(expected))).toString("hex");
  const options = { previewUpgradeBaseline: row.previewUpgradeBaseline, ...(row.pinBytes ? { manifestSha256: digest } : {}) };
  const launch = () => preflightPagesPinV1(row.origin, version, async () => new Response(served), options);
  if (!row.accepted) {
   await assert.rejects(launch, new RegExp(row.error), row.id);
   continue;
  }
  const pin = await launch();
  const response = { ok: () => true, request: () => ({ redirectedFrom: () => null }), body: async () => Buffer.from(served) };
  await verifyPagesBootPinV1(response, row.origin, pin, "baseline");
  await assert.rejects(verifyPagesBootPinV1(response, origin, pin, "baseline"), /loopback/);
  await assert.rejects(verifyPagesBootPinV1(response, row.origin, { version, entry, manifestSha256: digest }, "candidate"), /production release/);
 }
});
