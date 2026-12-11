import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { signedSpacePath, stageSignedDocument } from "./browser-signed-stage.mjs";
const cases=JSON.parse(readFileSync(new URL("./browser-signed-stage-cases.json",import.meta.url),"utf8"));
const token="session.v1."+"a".repeat(32)+"."+"b".repeat(64),origin="https://hub.example";
for(const c of cases){assert.equal(signedSpacePath(c.space),c.path);const events=[];let current="";const button={async getAttribute(name){return name==="aria-label"?"Open document":null},async textContent(){return ""},async focus(){events.push("focus")},async press(key){events.push(key)}};const page={async goto(url){current=url;events.push("goto:"+new URL(url).pathname)},async evaluate(fn,arg){assert.equal(new URL(current).origin,"https://app.example");assert.equal(arg.key,"semio.os.hub-session-capability.v1");assert.equal(JSON.parse(arg.value).origin,origin);events.push("session")},locator(selector){assert.equal(selector,'[data-ui-node-key='+JSON.stringify(c.row)+']');return{async waitFor(){events.push("row")},locator(){return{async count(){return 1},nth(){return button}}}}}};await stageSignedDocument(page,"https://app.example/",{origin,token,userId:"usr_test"},c.space,c.document);assert.deepEqual(events,["goto:/","session","goto:"+c.path,"row","focus","Enter"])}
await assert.rejects(()=>stageSignedDocument({},"https://app.example/",{origin:"https://hub.example/path",token,userId:"usr_test"},"a","b"));
console.log("signed staging: "+cases.length+" cases passed");
