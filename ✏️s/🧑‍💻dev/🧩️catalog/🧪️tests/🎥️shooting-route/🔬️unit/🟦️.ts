/** 🧭️ Runs the authored shooting route contract in the registered browser-source suite. */
import {expect, test} from "bun:test";
import {testShootingRouteV1} from "../🟦️.ts";
import {findWorkspaceRoot} from "../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

test("shooting route retains its Specific contribution after hub composition",()=>testShootingRouteV1(findWorkspaceRoot()));

test("the Shooting WGPU composition requests the renderer root captured by its caller", async()=>{
 const {createCapturedWgpuConfigurationV1}=await import("../../../🧊️wgpu/🟦️.ts");
 const rendererRoot="/products/renderer/prototype/cut/"+"a".repeat(64)+"/wasm";
 const captured=new Map([[rendererRoot,"/captured/renderer"]]);
 const verified=new Error("selected renderer root captured");
 const previous=process.env.SEMIO_BUILD_MODE;
 process.env.SEMIO_BUILD_MODE="prototype";
 try { expect(()=>createCapturedWgpuConfigurationV1({rootFor:path=>{
  expect(captured.get(path)).toBe("/captured/renderer");
  throw verified;
 },openFile:()=>undefined},"shooting",rendererRoot)).toThrow(verified);
 } finally {
  if(previous===undefined)delete process.env.SEMIO_BUILD_MODE;
  else process.env.SEMIO_BUILD_MODE=previous;
 }
});
