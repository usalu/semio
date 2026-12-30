import { test } from "bun:test";
import assert from "node:assert/strict";
import { readdir, mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import Ajv from "ajv";
import fixture from "./poc-native-browser-fixture.json" with { type: "json" };
import { parseNativeBrowserArgsV1, nativeBrowserSuffixV1, launchNativeBrowserV1, assertNativeCapabilitiesV1 } from "./poc-native-browser.mjs";
import { parseSmokeArgs } from "./poc-smoke-options.mjs";
import { classifyCapabilitiesV1 } from "./native-capabilities.mjs";

test("engine flags are explicit and Chromium remains the unchanged default", () => {
  const valid=new Ajv().compile({type:"object",required:["value","suffix","chromiumFlags"],additionalProperties:false,properties:{value:{enum:["chromium","webkit","firefox"]},suffix:{type:"string"},chromiumFlags:{type:"boolean"}}});
  assert.equal(parseSmokeArgs(["trial"]).browser,"chromium");
  for(const row of fixture.engines) { assert(valid(row)); const parsed=parseNativeBrowserArgsV1([`--browser=${row.value}`,"--retention"]); assert.equal(parsed.engine,row.value);assert.deepEqual(parsed.flags,["--retention"]);assert.equal(nativeBrowserSuffixV1(row.value),row.suffix);assert.equal(parseSmokeArgs(["trial",`--browser=${row.value}`]).browser,row.value); }
  for(const value of fixture.invalid) assert.throws(()=>parseNativeBrowserArgsV1([value]));
  assert.throws(()=>parseNativeBrowserArgsV1(["--browser=webkit","--browser=firefox"]));
  assert.throws(()=>parseNativeBrowserArgsV1(["--browser=chromium","--browser=chromium"]));
});

test("launch routes only Chromium flags and owns Firefox scratch even on refusal", async () => {
  const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/🗑️generated");
  await mkdir(generated,{recursive:true});
  const calls=[], closed=[], engines=Object.fromEntries(fixture.engines.map(row=>[row.value,{launch:async options=>(calls.push({engine:row.value,options}),{close:async()=>closed.push(row.value)})}]));
  const before=(await readdir(generated)).filter(x=>x.startsWith("native-firefox-")).sort();
  for(const row of fixture.engines) { const owned=await launchNativeBrowserV1(row.value,{engines,generated});assert.equal(calls.at(-1).engine,row.value);assert.equal(Array.isArray(calls.at(-1).options.args),row.chromiumFlags);await owned.dispose(); }
  assert.deepEqual(closed,fixture.engines.map(row=>row.value));
  assert.deepEqual((await readdir(generated)).filter(x=>x.startsWith("native-firefox-")).sort(),before);
  await assert.rejects(launchNativeBrowserV1("firefox",{generated,engines:{firefox:{launch:async()=>{throw Error("launch refused")}}}}),/launch refused/);
  assert.deepEqual((await readdir(generated)).filter(x=>x.startsWith("native-firefox-")).sort(),before);
  const failing=await launchNativeBrowserV1("firefox",{generated,engines:{firefox:{launch:async()=>({close:async()=>{throw Error("close refused")}})}}});
  await assert.rejects(failing.dispose(),/close refused/);
  assert.deepEqual((await readdir(generated)).filter(x=>x.startsWith("native-firefox-")).sort(),before);
});

test("missing required startup features refuse with the failing names", () => {
  const supported=Object.fromEntries(fixture.required.map(key=>[key,true]));
  assert.doesNotThrow(()=>assertNativeCapabilitiesV1(supported));
  assert.equal(classifyCapabilitiesV1({...supported,indexedDB:true,locks:true}),"full");
  for(const name of fixture.required) { assert.throws(()=>assertNativeCapabilitiesV1({...supported,[name]:false}),new RegExp(name)); assert.equal(classifyCapabilitiesV1({...supported,[name]:false,indexedDB:true,locks:true}),"none"); }
});
