import assert from "node:assert/strict";
import { test } from "node:test";
import { createHash } from "node:crypto";
import { EventEmitter } from "node:events";
import { tabHandoverJourneyV1 } from "./🤝️tab-handover.mjs";
import { pinnedNavigationV1, validateReleasePinV1 } from "./🔒️release-pin.mjs";
const html = Buffer.from("<title>Draw</title>");
const launchFile = { path: "index.html", bytes: html.length, sha256: createHash("sha256").update(html).digest("hex") };
const entry = "assets/entry.js";
const entryBody = Buffer.from("document.title = 'Draw';");
const entryFile = { path: entry, bytes: entryBody.length, sha256: createHash("sha256").update(entryBody).digest("hex") };
const origin = "https://example.test/";

function mockLaunch(page, manifestBody) {
  const frame = { url: () => origin };
  const emitResponse = (url, body, navigation = false) => {
    const request = { url: () => url, frame: () => frame, isNavigationRequest: () => navigation, redirectedFrom: () => null };
    const response = { url: () => url, ok: () => true, request: () => request, body: async () => body };
    page.emit("request", request);
    page.emit("response", response);
    return response;
  };
  return Object.assign(page, {
    mainFrame: () => frame,
    launch() {
      const document = emitResponse(origin, html, true);
      page.emit("framenavigated", frame);
      emitResponse(new URL("semio-release.json", origin).href, manifestBody);
      emitResponse(new URL(entry, origin).href, entryBody);
      return document;
    },
  });
}

test("refuses an unpinned journey before opening another tab",async()=>{
 let opened=false;
 await assert.rejects(tabHandoverJourneyV1({page:{context:()=>({newPage:()=>{opened=true;}})}},{pin:null}),/exact production release pin/);
 assert.equal(opened,false);
});

test("a second tab with a different release is refused before takeover",async()=>{
 const version="a".repeat(64),entry="assets/entry.js",events=[];
 const different = Buffer.from(JSON.stringify({schema:"semio.release/v1",kind:"release",version:"b".repeat(64),entry}));
 const second = Object.assign(mockLaunch(new EventEmitter(), different), {
   routeWebSocket: async () => {}, goto() { return this.launch(); },
   close: async () => events.push("closed"), waitForFunction: async () => events.push("ready"),
 });
 const first={context:()=>({newPage:async()=>second}),evaluate:async()=>{},locator:()=>({first:()=>({waitFor:async()=>{}})})};
 const draw={page:first,rectangle:async()=>events.push("rectangle")};
 await assert.rejects(tabHandoverJourneyV1(draw,{url:new URL("https://example.test/"),manifestUrl:"https://example.test/semio-release.json",pin:{version,entry},validate:validateReleasePinV1,ready:"ready",shapes:{first:[]}}),/version changed/);
 assert.deepEqual(events,["rectangle","closed"]);
});

test("the pinned two-tab flow checks each navigation and preserves handover order",async()=>{
 const pin={version:"a".repeat(64),entry:"assets/entry.js"},url=new URL("https://example.test/"),manifestUrl=new URL("semio-release.json",url).href,events=[];
 const manifest={schema:"semio.release/v1",kind:"release",...pin,files:[launchFile, entryFile]};
 const validate=(value,expected)=>{events.push("validate:"+value.version+":"+value.entry);return validateReleasePinV1(value,expected);};
 const location=(owner,selector)=>({first(){return this;},async waitFor(){events.push(owner+":visible:"+selector);},async isVisible(){return true;},async count(){return 0;},async click(){events.push(owner+":click:"+selector);},async boundingBox(){return {x:10,y:20,width:100,height:100};}});
 const second=Object.assign(mockLaunch(new EventEmitter(), Buffer.from(JSON.stringify(manifest))), {async routeWebSocket(){},async goto(){events.push("second:goto");return this.launch();},async reload(){events.push("second:reload");return this.launch();},async evaluate(fn){if(String(fn).includes("dataset.semioOsReady"))return "ready";events.push("second:settle");},async waitForFunction(fn,value){if(typeof value==="number")events.push("second:layers:"+value);else if(String(fn).includes("data-canvas-keyboard-utility"))events.push("second:rectangle-ready");},locator(selector){return location("second",selector);},keyboard:{async press(key){events.push("second:key:"+key);}},async close(){events.push("second:close");}});
 const first=Object.assign(mockLaunch(new EventEmitter(), Buffer.from(JSON.stringify(manifest))), {
  context:()=>({newPage:async()=>second}), async evaluate(){events.push("first:settle");}, locator(selector){return location("first",selector);},
 });
 await pinnedNavigationV1(first,manifestUrl,pin,validate,async()=>{events.push("first:goto");return first.launch();});
 const result=await tabHandoverJourneyV1({page:first,rectangle:async()=>events.push("first:rectangle")},{url,manifestUrl,pin,validate,ready:"ready",shapes:{first:[[.3,.3],[.4,.4]],second:[[.5,.3],[.7,.5]]}});
 assert.deepEqual(result,{followerBeforeTakeover:true,originalBecameFollower:true,layersAfterReload:2,releaseVersion:pin.version});
 assert.equal(events.filter(x=>x.startsWith("validate:")).length,3);
 const ordered=["first:goto","first:rectangle","first:settle","second:goto",'second:visible:[data-semio-save-state="browser-follower"]','second:click:[data-semio-save-state="browser-follower"] button','first:visible:[data-semio-save-state="browser-follower"]',"second:layers:1","second:key:r","second:key:ArrowRight",
  'second:visible:[id="shapeRect"][aria-pressed="true"]',"second:rectangle-ready",
  'second:visible:[data-canvas-keyboard-cursor="up"]',
  "second:key:Enter",'second:visible:[data-canvas-keyboard-cursor="down"]',
  "second:key:Shift+ArrowRight","second:key:Shift+ArrowDown","second:key:Enter",
  'second:visible:[data-canvas-keyboard-cursor="up"]',"second:layers:2","second:settle","second:reload","second:layers:2","second:close"];
 let from=0;for(const value of ordered){const at=events.indexOf(value,from);assert(at>=from,`missing or out-of-order ${value}: ${events.join(" | ")}`);from=at+1;}
});

test("refuses a second tab whose manifest bytes changed under the same release identity", async () => {
  const identity = { schema: "semio.release/v1", kind: "release", version: "a".repeat(64), entry: "assets/entry.js" };
  const expected = Buffer.from(JSON.stringify({ ...identity, files: [launchFile, entryFile] }));
  const supplied = Buffer.from(JSON.stringify({ ...identity, files: [launchFile, { ...entryFile, bytes: entryFile.bytes + 1 }] }));
  const pin = { version: identity.version, entry: identity.entry, manifestSha256: createHash("sha256").update(expected).digest("hex") };
  const url = "https://example.test/semio-release.json";
  const wrongPage = mockLaunch(new EventEmitter(), supplied);
  await assert.rejects(pinnedNavigationV1(wrongPage, url, pin, validateReleasePinV1, () => wrongPage.launch()), /release manifest SHA-256 changed/);
  const matchingPage = mockLaunch(new EventEmitter(), expected);
  await pinnedNavigationV1(matchingPage, url, pin, validateReleasePinV1, () => matchingPage.launch());
});
