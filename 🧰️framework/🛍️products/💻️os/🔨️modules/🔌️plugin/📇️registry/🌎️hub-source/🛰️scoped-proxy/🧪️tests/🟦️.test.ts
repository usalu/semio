import { describe, expect, it } from "bun:test";
import fixture from "../../../📦️deployment/🧪️tests/🧫️fixtures/🧩️plugin-module/🔣️.json";
import cases from "./🔣️.json";
import { createScopedTrustedModuleProxyV1, SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 as mount } from "../🟦️.ts";

const hub = "https://hub.example.test", ui = "http://127.0.0.1:5137", route = "/trusted-catalog/plugin-modules";
const manifest = new TextEncoder().encode(fixture.canonical.bytesUtf8);
const source = fixture.record;
const entry = { ...source, dependencies: [], dialectArtifactKinds: [], extendsPluginId: null, bundleSha256: fixture.canonical.sha256, bundleByteLength: manifest.byteLength, entry: JSON.parse(fixture.canonical.bytesUtf8).entry };
const outsider = { ...entry, pluginId: "other", packageId: "semio:other" };
const index = { schema: "semio.os.plugin-module-index/v1", generationId: "a".repeat(64), modules: [entry, outsider] };
const file = entry.entry;
const contents = Uint8Array.from(Buffer.from((fixture.contents as Record<string,string>)[file]!, "hex"));
const filePath = file.split("/").map(encodeURIComponent).join("/");
const scope = {revision:"revision-1",pluginIds:["note"]};
const make = (extra: Record<string,unknown> = {}) => {
  const calls: string[] = [];
  const fetcher = async (input: string | URL | Request) => {
    const url = String(input); calls.push(url);
    if (url === hub + route) return Response.json(index);
    if (url === hub + route + "/" + entry.bundleSha256) return new Response(manifest);
    if (url === hub + route + "/" + entry.bundleSha256 + "/" + filePath) return new Response(contents);
    return new Response(null,{status:404});
  };
  return {calls,proxy:createScopedTrustedModuleProxyV1({hubOrigin:hub,uiOrigin:ui,readScope:async () => scope,fetch:fetcher as typeof fetch,...extra})};
};
const request = (suffix = "", init?: RequestInit) => new Request(ui + mount + route + suffix, init);

describe("scoped trusted module proxy", () => {
  it("filters the validated catalog to issued IDs", async () => {
    const {proxy}=make(); const response=await proxy(request()); expect(response?.status).toBe(200);
    expect((await response!.json()).modules.map((m: {pluginId:string})=>m.pluginId)).toEqual(["note"]);
  });
  it("serves only an authorized canonical manifest and declared verified file", async () => {
    const {proxy}=make(); const manifestResponse=await proxy(request("/"+entry.bundleSha256));
    expect(new Uint8Array(await manifestResponse!.arrayBuffer())).toEqual(manifest);
    const fileResponse=await proxy(request("/"+entry.bundleSha256+"/"+filePath));
    expect(new Uint8Array(await fileResponse!.arrayBuffer())).toEqual(contents);
    expect((await proxy(request("/"+entry.bundleSha256+"/not-declared.js")))?.status).toBe(404);
  });
  for (const row of cases) it(row.name, async () => expect((await make().proxy(request(row.suffix)))?.status).toBe(row.status));
  it("refuses other methods and origins", async () => {
    const {proxy}=make(); expect((await proxy(request("",{method:"POST"})))?.status).toBe(405);
    expect((await proxy(new Request("https://evil.example"+mount+route)))?.status).toBe(404);
  });
  it("refuses a revoked scope before serving", async () => {
    let calls=0; const {proxy}=make({readScope:async()=>++calls===1?scope:{revision:"revision-2",pluginIds:[]}});
    expect((await proxy(request()))?.status).not.toBe(200);
  });
  it("refuses a redirect and tampered files", async () => {
    const redirect=make({fetch:async()=>new Response(null,{status:302,headers:{location:"https://evil.example"}})});
    expect((await redirect.proxy(request()))?.status).not.toBe(200);
    const {proxy}=make({fetch:async(input: string | URL | Request)=>{
      const url=String(input);if(url===hub+route)return Response.json(index);
      if(url===hub+route+"/"+entry.bundleSha256)return new Response(manifest);
      return new Response(new Uint8Array(contents.length).fill(1));
    }});
    expect((await proxy(request("/"+entry.bundleSha256+"/"+filePath)))?.status).not.toBe(200);
  });
  it("bounds oversized input and rejects membership change at the same revision", async () => {
    const oversized=make({fetch:async()=>new Response(new Uint8Array(4194305))});
    expect((await oversized.proxy(request()))?.status).not.toBe(200);
    let reads=0;
    const changed=make({readScope:async()=>++reads===1?scope:{revision:scope.revision,pluginIds:[]}});
    expect((await changed.proxy(request()))?.status).not.toBe(200);
  });
  it("refuses provenance mismatch", async () => {
    const changed={...index,modules:[{...entry,componentSha256:"2".repeat(64)},outsider]};
    const {proxy}=make({fetch:async(input:string|URL|Request)=>String(input)===hub+route?Response.json(changed):new Response(manifest)});
    expect((await proxy(request("/"+entry.bundleSha256)))?.status).not.toBe(200);
  });
  it("bounds concurrent responses and releases slots on cancellation", async () => {
    const {proxy}=make();const first=await proxy(request()),second=await proxy(request());
    expect(first?.status).toBe(200);expect(second?.status).toBe(200);expect((await proxy(request()))?.status).toBe(503);
    await first!.body!.cancel();await second!.body!.cancel();
    const after=await proxy(request());expect(after?.status).toBe(200);await after!.body!.cancel();
  });
  it("cancels a stalled scope read and stops a revoked response", async () => {
    const abort=new AbortController(),stalled=make({readScope:()=>new Promise(()=>{})});
    const pending=stalled.proxy(request("",{signal:abort.signal}));abort.abort();
    await expect(pending).rejects.toBeDefined();
    const many=Array.from({length:500},(_,i)=>({...entry,pluginId:"p"+String(i).padStart(4,"0")}));
    let live={revision:"stable",pluginIds:many.map(x=>x.pluginId)};
    const large=make({readScope:async()=>live,fetch:async()=>Response.json({...index,modules:many})});
    const response=await large.proxy(request());expect(response?.status).toBe(200);
    const reader=response!.body!.getReader();expect((await reader.read()).done).toBe(false);
    live={revision:"changed",pluginIds:[]};
    await expect((async()=>{for(;;){const part=await reader.read();if(part.done)break;}})()).rejects.toBeDefined();
  });
  it("rejects revocation during an upstream transfer", async () => {
    let live={revision:"live",pluginIds:["note"]};
    const bytes=new TextEncoder().encode(JSON.stringify(index));
    const {proxy}=make({readScope:async()=>live,fetch:async()=>new Response(new ReadableStream({start(controller){
      controller.enqueue(bytes.subarray(0,20));
      setTimeout(()=>{live={revision:"live",pluginIds:[]};try{controller.enqueue(bytes.subarray(20));controller.close();}catch{}},10);
    }}))});
    expect((await proxy(request()))?.status).not.toBe(200);
  });
  it("releases a response slot and stalled transport on abort", async () => {
    const responseAbort=new AbortController(), {proxy}=make();
    const result=await proxy(request("",{signal:responseAbort.signal}));expect(result?.status).toBe(200);
    responseAbort.abort();await expect(result!.arrayBuffer()).rejects.toBeDefined();
    const after=await proxy(request());expect(after?.status).toBe(200);await after!.body!.cancel();
    const transportAbort=new AbortController(),stalled=make({fetch:()=>new Promise(()=>{})});
    const pending=stalled.proxy(request("",{signal:transportAbort.signal}));setTimeout(()=>transportAbort.abort(),10);
    await expect(pending).rejects.toBeDefined();
  });
});
