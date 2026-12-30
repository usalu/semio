import { readFile, writeFile, lstat } from "node:fs/promises";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";
const ticket=fileURLToPath(new URL(".",import.meta.url)),root=resolve(ticket,"../../../../../../.."), require=createRequire(join(root,"package.json"));
const diff=require("diff"), base=JSON.parse(await readFile(new URL("./root-worker-mount-base.json",import.meta.url),"utf8"));
const args=process.argv.slice(2);if(args.length>1||args.some(a=>!["--check","--diff","--emit"].includes(a)))throw Error("Use --check, --diff or --emit; applying is intentionally delegated to the repository's coordinated landing owner");
const hash=s=>createHash("sha256").update(s).digest("hex"), before=new Map(), after=new Map();
for(const [path,digest] of Object.entries(base.files)){const full=join(root,path), st=await lstat(full);if(!st.isFile()||st.isSymbolicLink())throw Error(`unsafe source: ${path}`);const text=await readFile(full,"utf8");if(hash(text)!==digest)throw Error(`source drift: ${path}`);before.set(path,text);after.set(path,text)}
try{await lstat(join(root,base.newFile));throw Error("new worker path already exists")}catch(error){if(error.code!=="ENOENT")throw error}
const plugin=await readFile(new URL("./origin-worker-product-source.ts",import.meta.url),"utf8");if(hash(plugin)!==base.pluginSha256)throw Error("ticket plugin drift");after.set(base.newFile,plugin);
function replace(path,old,next){const text=after.get(path),count=text.split(old).length-1;if(count!==1)throw Error(`${path}: expected one anchor; got ${count}`);after.set(path,text.replace(old,next))}
const paths=Object.keys(base.files), find=s=>{const matches=paths.filter(p=>p.endsWith(s));assert.equal(matches.length,1,`path ${s}`);return matches[0]};
const schema=find("plugin-module/🌎️hub-source/🧬️schema/🔣️.json"), twin=find("plugin-module/🌎️hub-source/🧬️schema/🟦️.ts"), contract=find("build-tooling/📜️contract/🟦️.ts"),builder=find("dev/🏗️builder/🌐️vite/🟦️.ts"),host=find("dev/🪝️host-ports/🟦️.ts"),tests=find("tests/🗄️plugin-module-store/🟦️.ts");
replace(schema,'"required": ["name", "storeRoot", "serveRoute", "lockPrefix", "storeLock", "programSeparator"]','"required": ["name", "storeRoot", "serveRoute", "lockPrefix", "storeLock", "programSeparator", "workerScript"]');
replace(schema,'        "name": { "const": "semio-plugin-module-store-v1" },','        "name": { "const": "semio-plugin-module-store-v1" },\n        "workerScript": { "const": "/semio-origin-worker.js" },');
replace(schema,'    "name": "semio-plugin-module-store-v1",','    "name": "semio-plugin-module-store-v1",\n    "workerScript": "/semio-origin-worker.js",');
replace(twin,'name: string; storeRoot: string;','name: string; workerScript: string; storeRoot: string;');
replace(contract,'export type OwnedResolvedBuildConfig = {\n  readonly root: string;','export type OwnedResolvedBuildConfig = {\n  readonly root: string;\n  readonly base: string;\n  readonly command: "build" | "serve";\n  readonly publicDir: string | false;\n  readonly plugins: readonly Readonly<{ name: string }>[];');
replace(contract,'export type OwnedBuildOutput = { readonly type: string; readonly fileName: string; readonly facadeModuleId?: string | null };','export type OwnedBuildOutput = { readonly type: string; readonly fileName: string; readonly facadeModuleId?: string | null; readonly isEntry?: boolean; readonly imports?: readonly string[]; readonly dynamicImports?: readonly string[] };\nexport type OwnedBuildEmitContext = { emitFile(file: Readonly<{ type: "chunk"; id: string; fileName: string; preserveSignature: "strict" }>): string; error(message: string): never };');
replace(contract,'  buildEnd?(error?: Error): void | Promise<void>;','  buildStart?(this: OwnedBuildEmitContext): void | Promise<void>;\n  buildEnd?(error?: Error): void | Promise<void>;');
replace(contract,'handler(options: Readonly<{ dir?: string }>, bundle: Readonly<Record<string, OwnedBuildOutput & { code?: string }>>): void','handler(this: OwnedBuildEmitContext, options: Readonly<{ dir?: string }>, bundle: Readonly<Record<string, OwnedBuildOutput & { code?: string }>>): void');
replace(builder,'import { semioLocalHubSessionVitePlugin, semioDescriptorRouteGuardVitePlugin, semioServiceWorkerScopeVitePlugin, semioRuntimeChannelV1 } from "../../🔌️vite-plugins/🟦️.ts";','import { semioLocalHubSessionVitePlugin, semioDescriptorRouteGuardVitePlugin, semioRuntimeChannelV1 } from "../../🔌️vite-plugins/🟦️.ts";\nimport { originWorkerVitePlugin } from "../../🔌️vite-plugins/👷️origin-worker/🟦️.ts";\nimport { PLUGIN_MODULE_STORE_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";');
replace(builder,'const workspaceRoot = cutData?.workspaceRoot ?? repoRoot;','const workspaceRoot = cutData?.workspaceRoot ?? repoRoot;\nconst originWorkerEntry = path.resolve(workspaceRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🌎️hub-source/👷️service-worker/🟦️.ts");');
replace(builder,'frameworkOsViteServeAllowV1([repoRoot, pluginModulesDir, installedExtensionsDir, rendererModulesDir]','frameworkOsViteServeAllowV1([repoRoot, workspaceRoot, pluginModulesDir, installedExtensionsDir, rendererModulesDir]');
replace(builder,'    semioServiceWorkerScopeVitePlugin(),','    originWorkerVitePlugin(originWorkerEntry, PLUGIN_MODULE_STORE_V1.workerScript),');
replace(host,'import pluginModuleStoreWorkerUrl from "@semio-tech/plugin-registry/hub-source/service-worker?worker&url";','import { PLUGIN_MODULE_STORE_V1 } from "@semio-tech/framework/plugin-module/hub-source/schema";');
replace(host,'storeWorkerUrl: pluginModuleStoreWorkerUrl,','storeWorkerUrl: PLUGIN_MODULE_STORE_V1.workerScript,');
replace(tests,'    expect(PLUGIN_MODULE_STORE_V1).toEqual(storeSchema["x-semio-constants"]);','    expect(PLUGIN_MODULE_STORE_V1).toEqual(storeSchema["x-semio-constants"]);\n    const policyOracle = ajv.getSchema(`${storeSchema.$id}#/$defs/PluginModuleStoreV1`)!;\n    expect(policyOracle(PLUGIN_MODULE_STORE_V1)).toBe(true);\n    expect(policyOracle({ ...PLUGIN_MODULE_STORE_V1, workerScript: "/nested/worker.js" })).toBe(false);');
replace(tests,'      storeWorkerUrl: "/store-worker.js",','      storeWorkerUrl: PLUGIN_MODULE_STORE_V1.workerScript,');
replace(tests,'      serviceWorker: { register: async () => undefined, ready: Promise.resolve(), controller: {}, addEventListener: () => {} },','      serviceWorker: { register: async (url, options) => { expect(url).toBe(PLUGIN_MODULE_STORE_V1.workerScript); expect(options).toEqual({ type: "module", scope: "/" }); }, ready: Promise.resolve(), controller: {}, addEventListener: () => {} },');
const oldScope=find("dev/🔌️vite-plugins/🟦️.ts"), oldExport=find("typescript/🔌️vite-plugins/🟦️.ts");
const scopeStart="/** 👷️ Lets a service worker served from the module graph", scopeEnd="/** 🎫️ Serves the shell a FRESH development session";
const scopeText=after.get(oldScope), start=scopeText.indexOf(scopeStart), end=scopeText.indexOf(scopeEnd,start);
if(start<0||end<0||scopeText.indexOf(scopeStart,start+1)!==-1)throw Error("scope helper anchors drifted");
after.set(oldScope,scopeText.slice(0,start)+scopeText.slice(end));
replace(oldExport,", semioServiceWorkerScopeVitePlugin","");
const changed=[...after.keys()].sort(), report={version:1,files:changed,base:base.files,newFile:base.newFile};
const patches=new Map(changed.map(p=>[p,diff.createTwoFilesPatch(before.has(p)?`a/${p}`:"/dev/null",`b/${p}`,before.get(p)??"",after.get(p),"","",{context:3})]));
export function applyGuarded(inputs) {
 for(const [path,digest] of Object.entries(base.files)){const text=inputs.get(path);if(typeof text!=="string"||hash(text)!==digest)throw Error(`source drift: ${path}`)}
 if(inputs.has(base.newFile))throw Error("new worker path already exists");
 const result=new Map(inputs);
 for(const p of changed){const next=diff.applyPatch(inputs.get(p)??"",patches.get(p),{fuzzFactor:0});if(next===false)throw Error(`exact patch failed: ${p}`);result.set(p,next)}
 return result;
}
/** 🔒️ Requires an owner that atomically compares all hashes and commits all changes under repository area locks. */
export async function applyWithOwner(owner) {
 const expected={...base.files,[base.newFile]:null};
 const inputs=await owner.read(Object.keys(expected));
 const projected=applyGuarded(inputs);
 const changes=new Map(changed.map(path=>[path,projected.get(path)]));
 return owner.compareAndSwap(expected,changes);
}
const verified=applyGuarded(before);for(const p of changed)assert.equal(verified.get(p),after.get(p));
if(args.includes("--diff"))process.stdout.write([...patches.values()].join(""));
else if(args.includes("--emit")){const output=join(ticket,"🗑️generated","root-worker-mount.patch");await writeFile(output,[...patches.values()].join(""));console.log(output)}
else if (process.argv[1] && resolve(process.argv[1])===fileURLToPath(import.meta.url)) console.log(JSON.stringify(report,null,2));
export { before, after, base, root };
