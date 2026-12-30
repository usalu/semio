import { readFile, readdir } from "node:fs/promises";
import assert from "node:assert/strict";
const root=new URL("../../../../../../../",import.meta.url);
const os="🧰️framework/🛍️products/💻️os/";
const files={
 builder:os+"🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts",
 plugin:os+"🔨️modules/🧑‍💻dev/🔌️vite-plugins/🟦️.ts",
 pluginExport:os+"🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🔌️vite-plugins/🟦️.ts",
 host:os+"🔨️modules/🧑‍💻dev/🪝️host-ports/🟦️.ts",
 hub:os+"🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts",
 worker:os+"🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️service-worker/🟦️.ts",
 core:os+"🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🧊️core-cache/🟦️.ts",
 tests:os+"🧪️tests/🗄️plugin-module-store/🟦️.ts",
 lifecycle:os+"🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts"
};
const source=Object.fromEntries(await Promise.all(Object.entries(files).map(async([k,p])=>[k,await readFile(new URL(p,root),"utf8")])));
const anchors={
 builder:['export function createFrameworkOsDevConfig(', 'worker: { format: "es"', 'semioServiceWorkerScopeVitePlugin(),'],
 plugin:['export function semioServiceWorkerScopeVitePlugin()', 'res.setHeader("Service-Worker-Allowed", "/")'],
 pluginExport:['semioServiceWorkerScopeVitePlugin'],
 host:['import pluginModuleStoreWorkerUrl from "@semio-tech/plugin-registry/hub-source/service-worker?worker&url";', 'storeWorkerUrl: pluginModuleStoreWorkerUrl,'],
 hub:['storeWorkerUrl: string;', 'await options.serviceWorker.register(options.storeWorkerUrl, { type: "module", scope: "/" });', 'const store = () => options.caches.open(PLUGIN_MODULE_STORE_V1.name);'],
 worker:['serveStoredPluginModuleFileV1', 'pathname: `${PLUGIN_MODULE_STORE_V1.serveRoute}/*`', 'pathname: "/*"', 'scope.skipWaiting()', 'scope.clients.claim()'],
 core:['globalThis.caches.open("semio-component-cores-v1")', 'core.searchParams.get("h")', 'cache?.match(url)', 'cache.put(url, copy)'],
 tests:['createHubPluginSource({', 'storeWorkerUrl: "/store-worker.js"'],
 lifecycle:['hostPorts?.pluginDistribution?.hubPluginSource({','hubPluginSource?.ready()','hubPluginSource.installProgram(']
};
for(const [file, needles] of Object.entries(anchors))for(const needle of needles) assert.ok(source[file].includes(needle),`${file}: missing ${needle}`);
const variantsBase="✏️s/🧑‍💻dev/🎭️variants/";
async function discover(dir, prefix="") { const found=[]; for(const e of await readdir(new URL(dir+prefix,root),{withFileTypes:true})){const r=prefix+e.name;if(e.isDirectory())found.push(...await discover(dir,r+"/"));else if(/\.(ts|tsx)$/.test(e.name)&&!e.name.includes(".test.")){const path=dir+r,text=await readFile(new URL(path,root),"utf8");if(text.includes("createFrameworkOsDevConfig("))found.push(path)}}return found; }
const variants=await discover(variantsBase);assert.ok(variants.some(p=>p.includes("📘️stdio-pdf")));assert.ok(variants.some(p=>p.includes("📕️stdio-xlsx")));assert.ok(variants.length>=15);
const before='await options.serviceWorker.register(options.storeWorkerUrl, { type: "module", scope: "/" });';
const after='await options.serviceWorker.register(options.storeWorkerUrl, { type: "module", scope: "/", updateViaCache: "none" });';
assert.equal(source.hub.split(before).length,2,"registration drift");source.hub=source.hub.replace(before,after);
const oldOptions='options: Readonly<{ type: "module"; scope: string }>';assert.equal(source.hub.split(oldOptions).length,2);source.hub=source.hub.replace(oldOptions,'options: Readonly<{ type: "module"; scope: string; updateViaCache: "none" }>');
const oldImport='import pluginModuleStoreWorkerUrl from "@semio-tech/plugin-registry/hub-source/service-worker?worker&url";';assert.equal(source.host.split(oldImport).length,2);source.host=source.host.replace(oldImport,'import { ORIGIN_WORKER_PATH } from "@semio-tech/plugin-registry/origin-worker";');
const hostBefore='storeWorkerUrl: pluginModuleStoreWorkerUrl,';assert.equal(source.host.split(hostBefore).length,2);source.host=source.host.replace(hostBefore,'storeWorkerUrl: ORIGIN_WORKER_PATH,');
console.log(JSON.stringify({version:1,anchors:Object.values(anchors).flat().length,variants,sharedCaches:["PLUGIN_MODULE_STORE_V1.name","semio-component-cores-v1"],simulated:["hub registration updateViaCache","host root-path binding"],writes:0},null,2));
