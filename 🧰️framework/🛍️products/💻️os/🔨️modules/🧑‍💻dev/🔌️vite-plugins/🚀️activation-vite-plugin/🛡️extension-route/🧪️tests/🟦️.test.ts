import { expect, test } from "bun:test";
import cases from "./🔣️.json";
import { extensionRouteOwnerV1, createExtensionPublicationGateV1, createExtensionRouteGuardV1, createCommittedSnapshotCacheV1, verifyCommittedExtensionV1, completedStoreInstallationV1 } from "../🟦️.ts";

const options = { extensionRoute:"/extensions", moduleRoute:"/modules", installRoot:"/private/extensions", moduleRoot:"/private/modules", sourceModuleRoot:"/shared/modules", directories:new Map([["owned","owned"]]) };
test("extension route ownership covers raw and installed browser paths without claiming external installs", () => {
  for (const row of cases) expect(extensionRouteOwnerV1(row.url, options)).toBe(row.expected);
  expect(extensionRouteOwnerV1("/assets/owned/🌉️bridge.js", {...options,playRoot:"/play",installRoot:"/play/assets"})).toBe("owned");
});
test("a publication waits for active responses and blocks new responses until it finishes", async () => {
  const gate = createExtensionPublicationGateV1(), trace:string[] = [];
  const releaseRead = await gate.read();
  const write = gate.write(async () => { trace.push("write"); });
  const next = gate.read().then(release => { trace.push("next-read"); release(); });
  await Promise.resolve();
  expect(trace).toEqual([]);
  releaseRead();
  await write; await next;
  expect(trace).toEqual(["write", "next-read"]);
});


test("browser files refuse uncommitted generations while unrelated external routes continue", async () => {
  const { EventEmitter } = await import("node:events");
  const gate = createExtensionPublicationGateV1();
  let committed = false;
  const handle = createExtensionRouteGuardV1(options, gate, async () => committed);
  const request = async (url: string) => {
    const response = Object.assign(new EventEmitter(), { statusCode: 200, setHeader() {}, end() { this.emit("finish"); } });
    let next = false;
    await handle({ url }, response, () => { next = true; response.emit("finish"); });
    return { status: response.statusCode, next };
  };
  expect(await request("/extensions/owned/🌉️bridge.js")).toEqual({status:503,next:false});
  expect(await request("/extensions/owned/component.wasm")).toEqual({status:503,next:false});
  expect(await request("/modules/owned/🔣️.json")).toEqual({status:503,next:false});
  expect(await request("/@fs//private/extensions/owned/🌉️bridge.js")).toEqual({status:503,next:false});
  expect(await request("/extensions/external/🌉️bridge.js")).toEqual({status:200,next:true});
  expect(await request("/extensions/install")).toEqual({status:200,next:true});
  committed = true;
  expect(await request("/extensions/owned/🌉️bridge.js")).toEqual({status:200,next:true});
});


test("generation checks reuse only unchanged verified snapshots", async () => {
  const cache = createCommittedSnapshotCacheV1(), state = { key: "one", calls: 0 };
  const fingerprint = () => state.key;
  const verify = async () => { state.calls++; return true; };
  expect(await cache("id",fingerprint,verify)).toBe(true);
  expect(await cache("id",fingerprint,verify)).toBe(true);
  expect(state.calls).toBe(1);
  state.key = "two";
  expect(await cache("id",fingerprint,async () => { state.key = "three"; return true; })).toBe(false);
  expect(await cache("id",fingerprint,verify)).toBe(true);
  expect(state.calls).toBe(2);
});


test("seeded and private installations require the exact committed package bytes", async () => {
  const owned = {artifactSha256:"package",rebuiltAt:10}, shared = {artifactSha256:"shared",rebuiltAt:9};
  const verify = (digest:string, hash:string, bytes=true) => verifyCommittedExtensionV1(owned,shared,async()=>digest,async row=>row.artifactSha256===hash && bytes);
  expect(await verify("package","package")).toBe(true);
  expect(await verify("package","shared")).toBe(true);
  expect(await verify("other","shared")).toBe(false);
  expect(await verify("package","uncommitted")).toBe(false);
  expect(await verify("package","shared",false)).toBe(false);
  const qualified={artifactSha256:"support+package",rebuiltAt:10};
  expect(await verifyCommittedExtensionV1(qualified,undefined,async()=>["package","support+package"],async()=>true)).toBe(true);
  expect(await verifyCommittedExtensionV1(qualified,undefined,async()=>["package","other"],async()=>true)).toBe(false);
});


test("explicit store replacements remain available only after store metadata commits", () => {
  const metadata={extensionId:"owned",directoryName:"owned-dir",moduleUrl:"/extensions/owned-dir/🌉️bridge.js",packageHash:"a".repeat(64),installedAt:20};
  const expected={pluginId:"owned",directoryName:"owned-dir",moduleUrl:metadata.moduleUrl};
  expect(completedStoreInstallationV1(metadata,expected,false,true,true)).toBe(true);
  expect(completedStoreInstallationV1(undefined,expected,false,true,true)).toBe(false);
  expect(completedStoreInstallationV1(metadata,expected,true,true,true)).toBe(false);
  expect(completedStoreInstallationV1(metadata,expected,false,false,true)).toBe(false);
  expect(completedStoreInstallationV1(metadata,expected,false,true,false)).toBe(false);
});


test("concurrent requests share one verification per generation", async () => {
  const cache = createCommittedSnapshotCacheV1(); let calls = 0, release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const verify = async () => { calls++; await gate; return true; };
  const a = cache("id", () => "generation", verify), b = cache("id", () => "generation", verify);
  expect(calls).toBe(1);
  release();
  expect(await Promise.all([a,b])).toEqual([true,true]);
});


test("HTTP extension endpoints reject a partial publication and recover after commit", async () => {
  const { createServer } = await import("node:http");
  const gate = createExtensionPublicationGateV1(); let committed = false;
  const guard = createExtensionRouteGuardV1(options, gate, async () => committed);
  const server = createServer((req,res) => { void guard(req,res,() => { res.statusCode=200; res.end("bytes"); }); });
  await new Promise<void>(resolve => server.listen(0,"127.0.0.1",resolve));
  try {
    const address = server.address(); if (!address || typeof address === "string") throw Error("No test port");
    const root = `http://127.0.0.1:${address.port}`;
    for (const path of ["/extensions/owned/🌉️bridge.js", "/extensions/owned/component.wasm", "/extensions/owned/🔣️.json", "/@fs//private/extensions/owned/🌉️bridge.js"]) expect((await fetch(root+path)).status).toBe(503);
    expect((await fetch(root+"/extensions/external/🌉️bridge.js")).status).toBe(200);
    await gate.write(async () => { committed = true; });
    expect((await fetch(root+"/extensions/owned/🌉️bridge.js")).status).toBe(200);
  } finally { await new Promise<void>((resolve,reject) => server.close(error => error ? reject(error) : resolve())); }
});

