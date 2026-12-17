/** 🧊 Report headless Chromium WebGPU adapter availability without Draw. */
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const flags=["--use-angle=swiftshader","--enable-unsafe-swiftshader","--renderer-process-limit=1",...(process.argv.includes("--experimental")?["--enable-unsafe-webgpu","--use-webgpu-adapter=swiftshader"]:[])];
const browser=await chromium.launch({headless:true,args:flags});
try {
 const page=await browser.newPage();page.setDefaultTimeout(15000);
 await page.route("http://127.0.0.1/",(route:any)=>route.fulfill({status:200,contentType:"text/html",body:"<!doctype html><title>adapter</title>"}));
 await page.goto("http://127.0.0.1/");
 const result=await page.evaluate(async()=>{
  const gpu=(navigator as any).gpu;if(!gpu)return {secure:isSecureContext,gpu:false};
  try {const adapter=await gpu.requestAdapter();if(!adapter)return {secure:isSecureContext,gpu:true,adapter:false};
   const info=adapter.info?{vendor:adapter.info.vendor,architecture:adapter.info.architecture,device:adapter.info.device,description:adapter.info.description,isFallbackAdapter:adapter.info.isFallbackAdapter}:null;
   const device=await adapter.requestDevice();device.destroy();return {secure:isSecureContext,gpu:true,adapter:true,device:true,info};
  }catch(error){return {secure:isSecureContext,gpu:true,error:String(error)}}
 });
 console.log(JSON.stringify({chromium:browser.version(),flags,...result}));
} finally {await browser.close()}
