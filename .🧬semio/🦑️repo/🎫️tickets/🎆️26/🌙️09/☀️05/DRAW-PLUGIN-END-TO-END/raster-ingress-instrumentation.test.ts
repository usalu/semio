/** 🧪️ Ensures diagnostics bind to the real host seams without exposing file contents. */
import {test,expect} from "bun:test";
import {instrumentRasterIngress} from "./raster-ingress-instrumentation.mjs";
const host="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const paths=[host+"/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts",host+"/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts",host+"/🛠️ShellHelpers/🎞️media-import/🟦️.ts",host+"/🏛️ShellHost/🛫️spawned-session/🟢️request-service-operation/🟦️.ts",host+"/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts"];
test("instrumentation binds both raw and transpiled host modules",async()=>{
 const transpiler=new Bun.Transpiler({loader:"ts"});
 const {transformWithEsbuild}=await import(Bun.resolveSync("vite",process.cwd()+"/✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
 for(const path of paths){
  const source=await Bun.file(path).text();
  const transformed=transpiler.transformSync(source);
  const vite=(await transformWithEsbuild(source,path,{loader:"ts",format:"esm"})).code;
  for(const candidate of [source,transformed,transformed.replace(/\bundefined\b/g,"void 0"),vite]){
   const transformed=instrumentRasterIngress(path,candidate);
   expect(transformed.markers.length).toBe(path.includes("document-load-effects")?6:path.endsWith("original-media-sender.ts")?5:2);
   expect(transformed.source).toContain("__ioProbe");
   expect(()=>transpiler.transformSync(transformed.source)).not.toThrow();
  }
 }
});
test("duplicate public entry re-exports are passed through",async()=>{
 const path="🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
 const source=await Bun.file(path).text();
 const {transformWithEsbuild}=await import(Bun.resolveSync("vite",process.cwd()+"/✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
 const vite=(await transformWithEsbuild(source,path,{loader:"ts",format:"esm"})).code;
 for(const candidate of [source,new Bun.Transpiler({loader:"ts"}).transformSync(source),vite]){
  expect(instrumentRasterIngress(path,candidate)).toEqual({source:candidate,markers:[]});
 }
});
