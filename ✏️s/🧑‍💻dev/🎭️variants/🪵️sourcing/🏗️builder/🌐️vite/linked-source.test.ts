import {test,expect} from "bun:test";
import {createServer} from "node:http";
import {join} from "node:path";
import {repositoryCachePartitionRootDataV1} from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import {specificOsDevBuildInventoryV1} from "../../../../🧩️catalog/📦️packages/🟦️typescript/🏗️builder/🟦️.ts";
import {createFrameworkOsDevConfig} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import {MODULE_PLUGIN_ROUTE,MODULE_EXTENSION_ROUTE,moduleDirectoryName} from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";
import fixture from "./linked-source.fixture.json";

test("real Sourcing config installs the linked guard ahead of local routes",async()=>{
 const keys=["SEMIO_PLUGIN","S_HUB_URL","S_LOCAL_ONLY","SEMIO_DEV_MODULE_SOURCE","SEMIO_VITE_CACHE_DIRECTORY"],before=keys.map(k=>process.env[k]);
 try{
  process.env.SEMIO_VITE_CACHE_DIRECTORY=join(repositoryCachePartitionRootDataV1(process.cwd(),"products"),"vite","linked-source-test");process.env.SEMIO_PLUGIN="sourcing";process.env.S_HUB_URL="http://127.0.0.1:8789";delete process.env.S_LOCAL_ONLY;process.env.SEMIO_DEV_MODULE_SOURCE="external-hub";
  const inventory=specificOsDevBuildInventoryV1(),config=createFrameworkOsDevConfig({inventory:{...inventory,activation:()=>({plugins:[]} as never)},brands:[],browserSessionFactories:[],browserEntry:"/test.ts"});
  const result=await config({command:"serve",mode:"prototype"}),plugins=(result.plugins as any[]).flat(Infinity),index=plugins.findIndex(p=>p?.name==="semio-linked-hub-module-guard"),descriptor=plugins.findIndex(p=>p?.name==="semio-descriptor-route-guard");
  expect(index).toBeGreaterThanOrEqual(0);expect(index).toBeLessThan(descriptor);
  const handlers:Function[]=[];for(const plugin of plugins.filter(p=>p?.name==="semio-linked-hub-module-guard"))plugin.configureServer({middlewares:{use:(handler:Function)=>handlers.push(handler)}});
  const server=createServer((req,res)=>{let i=0;const next=()=>{const handler=handlers[i++];if(handler)handler(req,res,next);else{res.statusCode=204;res.end();}};next();});await new Promise<void>(r=>server.listen(0,"127.0.0.1",r));
  try{const address=server.address();if(!address||typeof address==="string")throw Error("listener required");const route=`${MODULE_PLUGIN_ROUTE}/${moduleDirectoryName("sourcing",inventory.plugins)}`;const owned=inventory.extensions.filter(row=>row.extends==="sourcing");expect(owned.map(row=>row.pluginId).sort()).toEqual(["sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"]);for(const extension of owned){for(const base of [MODULE_PLUGIN_ROUTE,MODULE_EXTENSION_ROUTE]){const response=await fetch(`http://127.0.0.1:${address.port}${base}/${extension.directoryName}/asset.wasm`);expect(response.status).toBe(404);expect(response.headers.get("x-semio-dev-module-source")).toBe("external-hub");}}for(const path of [`${MODULE_PLUGIN_ROUTE}/🪞️vendor/font.woff2`,`${MODULE_PLUGIN_ROUTE}/🧩️shards/file.wasm`,`${MODULE_EXTENSION_ROUTE}/unrelated/file.wasm`]){const response=await fetch(`http://127.0.0.1:${address.port}${path}`);expect(response.status).toBe(204);expect(response.headers.get("x-semio-dev-module-source")).toBeNull();}for(const row of fixture.paths){const response=await fetch(`http://127.0.0.1:${address.port}${route}${row.suffix}`);expect(response.status).toBe(row.status);expect(response.headers.get("x-semio-dev-module-source")).toBe(row.source);}}
  finally{await new Promise<void>(r=>server.close(()=>r()));}
  delete process.env.SEMIO_DEV_MODULE_SOURCE;const unlinked=await config({command:"serve",mode:"prototype"});expect((unlinked.plugins as any[]).flat(Infinity).some(p=>p?.name==="semio-linked-hub-module-guard")).toBe(false);
  process.env.SEMIO_DEV_MODULE_SOURCE="external-hub";await expect(config({command:"build",mode:"prototype"})).rejects.toThrow("External Hub module source requires a linked development serve");
 }finally{keys.forEach((key,i)=>{if(before[i]===undefined)delete process.env[key];else process.env[key]=before[i];});}
});
