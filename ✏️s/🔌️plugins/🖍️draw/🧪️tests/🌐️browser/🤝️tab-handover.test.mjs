import assert from "node:assert/strict";
import { test } from "node:test";
import { createHash } from "node:crypto";
import { pinnedNavigationV1, tabHandoverJourneyV1 } from "./🤝️tab-handover.mjs";
import { validateReleasePinV1 } from "./🔒️release-pin.mjs";

test("refuses an unpinned journey before opening another tab",async()=>{
 let opened=false;
 await assert.rejects(tabHandoverJourneyV1({page:{context:()=>({newPage:()=>{opened=true;}})}},{pin:null}),/exact production release pin/);
 assert.equal(opened,false);
});

test("a second tab with a different release is refused before takeover",async()=>{
 const version="a".repeat(64),entry="assets/entry.js",events=[];
 const response={ok:()=>true,request:()=>({redirectedFrom:()=>null}),body:async()=>Buffer.from(JSON.stringify({schema:"semio.release/v1",kind:"release",version:"b".repeat(64),entry}))};
 const second={on(){},routeWebSocket:async()=>{},waitForResponse:async()=>response,goto:async()=>{},close:async()=>events.push("closed"),waitForFunction:async()=>{events.push("ready");}};
 const first={context:()=>({newPage:async()=>second}),evaluate:async()=>{},locator:()=>({first:()=>({waitFor:async()=>{}})})};
 const draw={page:first,rectangle:async()=>events.push("rectangle")};
 await assert.rejects(tabHandoverJourneyV1(draw,{url:new URL("https://example.test/"),manifestUrl:"https://example.test/semio-release.json",pin:{version,entry},validate:validateReleasePinV1,ready:"ready",shapes:{first:[]}}),/version changed/);
 assert.deepEqual(events,["rectangle","closed"]);
});

test("the pinned two-tab flow checks each navigation and preserves handover order",async()=>{
 const pin={version:"a".repeat(64),entry:"assets/entry.js"},url=new URL("https://example.test/"),manifestUrl=new URL("semio-release.json",url).href,events=[];
 const manifest={schema:"semio.release/v1",kind:"release",...pin};
 const response={url:()=>manifestUrl,ok:()=>true,request:()=>({redirectedFrom:()=>null}),body:async()=>Buffer.from(JSON.stringify(manifest))};
 const validate=(value,expected)=>{events.push("validate:"+value.version+":"+value.entry);return validateReleasePinV1(value,expected);};
 const location=(owner,selector)=>({first(){return this;},async waitFor(){events.push(owner+":visible:"+selector);},async isVisible(){return true;},async count(){return 0;},async click(){events.push(owner+":click:"+selector);},async boundingBox(){return {x:10,y:20,width:100,height:100};}});
 const second={on(){},async routeWebSocket(){},async waitForResponse(predicate){assert(predicate(response));events.push("second:response");return response;},async goto(){events.push("second:goto");},async reload(){events.push("second:reload");},async evaluate(fn){if(String(fn).includes("dataset.semioOsReady"))return "ready";events.push("second:settle");},async waitForFunction(fn,value){if(typeof value==="number")events.push("second:layers:"+value);else if(String(fn).includes("shapeRect"))events.push("second:rectangle-ready");},locator(selector){return location("second",selector);},keyboard:{async press(key){events.push("second:key:"+key);}},mouse:{async move(x,y){events.push(`second:move:${x},${y}`);},async down(){events.push("second:down");},async up(){events.push("second:up");}},async close(){events.push("second:close");}};
 const first={context:()=>({newPage:async()=>second}),async waitForResponse(predicate){assert(predicate(response));events.push("first:response");return response;},async evaluate(){events.push("first:settle");},locator(selector){return location("first",selector);}};
 await pinnedNavigationV1(first,manifestUrl,pin,validate,async()=>events.push("first:goto"));
 const result=await tabHandoverJourneyV1({page:first,rectangle:async()=>events.push("first:rectangle")},{url,manifestUrl,pin,validate,ready:"ready",shapes:{first:[[.3,.3],[.4,.4]],second:[[.5,.3],[.7,.5]]}});
 assert.deepEqual(result,{followerBeforeTakeover:true,originalBecameFollower:true,layersAfterReload:2,releaseVersion:pin.version});
 assert.equal(events.filter(x=>x.startsWith("validate:")).length,3);
 const ordered=["first:goto","first:rectangle","first:settle","second:goto",'second:visible:[data-semio-save-state="browser-follower"]','second:click:[data-semio-save-state="browser-follower"] button','first:visible:[data-semio-save-state="browser-follower"]',"second:layers:1","second:key:r","second:rectangle-ready","second:down","second:up","second:layers:2","second:settle","second:reload","second:layers:2","second:close"];
 let from=0;for(const value of ordered){const at=events.indexOf(value,from);assert(at>=from,`missing or out-of-order ${value}: ${events.join(" | ")}`);from=at+1;}
});

test("refuses a second tab whose manifest bytes changed under the same release identity", async () => {
  const identity = { schema: "semio.release/v1", kind: "release", version: "a".repeat(64), entry: "assets/entry.js" };
  const expected = Buffer.from(JSON.stringify({ ...identity, files: [{ path: identity.entry, bytes: 42 }] }));
  const supplied = Buffer.from(JSON.stringify({ ...identity, files: [{ path: identity.entry, bytes: 43 }] }));
  const pin = { version: identity.version, entry: identity.entry, manifestSha256: createHash("sha256").update(expected).digest("hex") };
  const url = "https://example.test/semio-release.json";
  const page = { waitForResponse: async () => ({ ok: () => true, request: () => ({ redirectedFrom: () => null }), body: async () => supplied }) };
  await assert.rejects(pinnedNavigationV1(page, url, pin, validateReleasePinV1, async () => {}), /release manifest SHA-256 changed/);
  page.waitForResponse = async () => ({ ok: () => true, request: () => ({ redirectedFrom: () => null }), body: async () => expected });
  await pinnedNavigationV1(page, url, pin, validateReleasePinV1, async () => {});
});
