import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import Ajv from "ajv";
import { mobilePinnedNavigateV1,mobileRectangleTouchV1 } from "./mobile-rectangle-dec30.mjs";
const fixture=JSON.parse(await readFile(new URL("./mobile-rectangle-dec30.json",import.meta.url),"utf8"));
test("a touch rectangle starts, moves within the canvas and releases",async()=>{
 const schema=JSON.parse(await readFile(new URL("./mobile-rectangle-dec30.schema.json",import.meta.url),"utf8"));assert.equal(new Ajv().validate(schema,fixture),true);
 const events=[],send=async(type,data)=>events.push({type,...data});
 await mobileRectangleTouchV1(send,{x:10,y:23,width:200,height:300},fixture);
 assert.equal(events.length,fixture.steps+2);
 assert.deepEqual(events[0],{type:"touchStart",touchPoints:[fixture.expectedStart]});
 assert.deepEqual(events.at(-2),{type:"touchMove",touchPoints:[fixture.expectedEnd]});
 assert.deepEqual(events.at(-1),{type:"touchEnd",touchPoints:[]});
});
test("a failed move releases the active pointer",async()=>{
 const events=[];await assert.rejects(mobileRectangleTouchV1(async(type,data)=>{events.push(type);if(type==="touchMove")throw Error("injected");},{x:10,y:23,width:200,height:300},fixture),/injected/);
 assert.deepEqual(events,["touchStart","touchMove","touchEnd"]);
});

test("cold and reload require the same browser-observed release",async()=>{
 const pin={version:"a".repeat(64),entry:"assets/entry.js"},origin="https://example.test/",seen=[];let version=pin.version;
 const manifest=()=>({url:()=>origin+"semio-release.json",ok:()=>true,request:()=>({redirectedFrom:()=>null}),json:async()=>({schema:"semio.release/v1",kind:"release",version,entry:pin.entry})});
 const page={waitForResponse:async predicate=>{const response=manifest();assert(predicate(response));return response;}};
 const action=phase=>async()=>{seen.push(phase);return {status:()=>200};};
 await mobilePinnedNavigateV1(page,origin,pin,"cold",action("cold"));
 await mobilePinnedNavigateV1(page,origin,pin,"reload",action("reload"));
 version="b".repeat(64);await assert.rejects(mobilePinnedNavigateV1(page,origin,pin,"reload",action("bad")),/reload.*semio-release.json.*version changed/);
 assert.deepEqual(seen,["cold","reload","bad"]);
});
