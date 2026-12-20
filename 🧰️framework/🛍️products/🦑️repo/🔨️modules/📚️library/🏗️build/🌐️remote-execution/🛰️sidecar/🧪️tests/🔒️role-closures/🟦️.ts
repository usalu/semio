/** 🔒️ Law: a worker whose checkout is briefly skewed must keep every sidecar role alive. Each role is launched through the one sealed-fallback mechanism and probed over the modules it really needs (`SIDECAR_PROBED_MODULES_V1`); the import closure of every role is walked for modules that read a JSON file of another module while they load, the fault that crash-looped the agent (`schema.definitions.PredicateOrder.const`). The reads known today are the census beside this test; a new one, or one that was fixed and not removed, fails it.
 * @see ../../🚦️ready/🪂️sealed-fallback/🟦️.ts @see ../../../../../../🤝️shared-worktree/🔁️replica/🧪️tests/🔒️boot-schema-reads.test.ts */
import {expect,test} from "bun:test";
import {existsSync,readFileSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {staticImportClosureV1} from "../../../../../../🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts";
import {eagerCrossModuleReadsV1} from "../../../../../../🤝️shared-worktree/🛡️resilience/🧪️tests/🔒️eager-reads/🧰️detector.ts";
import {SIDECAR_PROBED_MODULES_V1} from "../../🟦️.ts";
import census from "./🧫️census.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),sidecar=resolve(here,"..",".."),repository=(()=>{let folder=sidecar;while(basename(folder)!=="🧰️framework"&&dirname(folder)!==folder)folder=dirname(folder);return dirname(folder);})();
const relativeSidecar=sidecar.slice(repository.length+1).split(/[\\/]/u).join("/");

const readsOfRole=async(role:keyof typeof SIDECAR_PROBED_MODULES_V1):Promise<string[]>=>{
 const entries=[`${relativeSidecar}/🟦️.ts`,...SIDECAR_PROBED_MODULES_V1[role].map(module=>`${relativeSidecar}/${module}/🟦️.ts`)];
 const closure=(await staticImportClosureV1(repository,entries)).filter(path=>/\.(?:ts|mjs|js)$/u.test(path)&&!path.includes("/🧪️tests/"));
 expect(closure.length,role).toBeGreaterThan(20);
 return closure.flatMap(path=>eagerCrossModuleReadsV1(path,readFileSync(resolve(repository,...path.split("/")),"utf8"))).map(read=>`${read.reader} :: ${read.access}`);
};

test("every sidecar role is probed over modules that exist and is dispatched by the launcher",()=>{
 const source=readFileSync(join(sidecar,"🟦️.ts"),"utf8");
 for(const [role,modules] of Object.entries(SIDECAR_PROBED_MODULES_V1)){
  expect(modules.length,role).toBeGreaterThan(0);
  for(const module of modules)expect(existsSync(join(sidecar,module,"🟦️.ts")),`${role}: ${module}`).toBe(true);
  expect(source.includes(`role==="${role}"`)||role==="scheduler",role).toBe(true);
 }
 expect(Object.keys(SIDECAR_PROBED_MODULES_V1).sort()).toEqual(["agent","cache","graph","health","pool","ready","scheduler","spool"]);
});

test("no sidecar role loads a new module that reads a JSON file of another module at import time; the known reads are the census",async()=>{
 const found=new Set<string>();
 for(const role of Object.keys(SIDECAR_PROBED_MODULES_V1) as (keyof typeof SIDECAR_PROBED_MODULES_V1)[])for(const row of await readsOfRole(role))found.add(row);
 const known=new Set<string>(census);
 expect([...found].filter(row=>!known.has(row)).sort(),"new eager cross-module read in a role closure").toEqual([]);
 expect([...known].filter(row=>!found.has(row)).sort(),"fixed read still in the census: remove it").toEqual([]);
});
