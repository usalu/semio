import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { firefoxAppDataV1 } from "./poc-firefox-app-data.mjs";

const enginesV1 = ["chromium", "webkit", "firefox"];

/** 🧭 Removes one exact engine flag and rejects unknown or repeated selections. */
export function parseNativeBrowserArgsV1(args) {
  let engine;
  const flags=[];
  for(const arg of args) {
    if(!arg.startsWith("--browser=")) { flags.push(arg); continue; }
    assert.equal(engine,undefined,"Choose one browser engine");
    engine=arg.slice("--browser=".length);
    assert(enginesV1.includes(engine),`Unsupported browser engine: ${engine}`);
  }
  return {engine:engine??"chromium",flags};
}

/** 🏷️ Keeps Chromium evidence names unchanged while separating other engines. */
export function nativeBrowserSuffixV1(engine) {
  assert(enginesV1.includes(engine),`Unsupported browser engine: ${engine}`);
  return engine === "chromium" ? "" : `-${engine}`;
}

/** 🦊 Launches a browser and owns the disposable Firefox application data until close. */
export async function launchNativeBrowserV1(engine, {engines,generated}) {
  assert(enginesV1.includes(engine) && engines[engine],`Unsupported browser engine: ${engine}`);
  let scratch;
  try {
    let extra={};
    if(engine==="firefox") { await mkdir(generated,{recursive:true}); scratch=await mkdtemp(join(generated,"native-firefox-")); extra=await firefoxAppDataV1(scratch); }
    else if(engine==="chromium") extra={args:["--enable-unsafe-webgpu","--enable-unsafe-swiftshader","--use-angle=swiftshader"]};
    const browser=await engines[engine].launch({downloadsPath:join(generated,"downloads"),...extra});
    return {browser,dispose:async()=>{try{await browser.close()}finally{if(scratch)await rm(scratch,{recursive:true,force:true});}}};
  } catch(error) {
    if(scratch)await rm(scratch,{recursive:true,force:true});
    throw error;
  }
}

/** 🧪 Refuses missing native editor startup prerequisites by name. */
export function assertNativeCapabilitiesV1(value) {
  const missing=["worker","suspending","promising","streaming","decompression"].filter(key=>value[key]!==true);
  assert.equal(missing.length,0,`Native editor startup capability unavailable: ${missing.join(", ")}`);
}

/** 🔎 Observes startup APIs in the actual page realm; the application remains the execution witness. */
export async function inspectNativeCapabilitiesV1(page) {
  const value=await page.evaluate(()=>({
    worker:typeof Worker==="function",
    suspending:typeof WebAssembly?.Suspending==="function",
    promising:typeof WebAssembly?.promising==="function",
    streaming:typeof WebAssembly?.compileStreaming==="function",
    decompression:typeof DecompressionStream==="function",
  }));
  assertNativeCapabilitiesV1(value);
  return value;
}
