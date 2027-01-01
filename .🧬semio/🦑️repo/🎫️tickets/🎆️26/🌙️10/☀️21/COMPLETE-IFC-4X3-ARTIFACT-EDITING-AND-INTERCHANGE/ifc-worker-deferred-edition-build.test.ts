/** 🧪 Verifies the worker fetch graph keeps earlier IFC editing outside native bootstrap. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {inspectIfcWorkerDependencies} from "./ifc-worker-deferred-build-graph.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
const enabled=!!process.env.IFC_POC_TEST_DIR;
test.if(enabled)("native IFC4.3 bootstrap excludes the earlier-edition editor chunk",async()=>{
 const root=resolve(process.env.IFC_POC_TEST_DIR!),pin=process.env.IFC_POC_TEST_MANIFEST!;
 await readPinnedStandaloneIfcSite(root,pin);
 const graph=await inspectIfcWorkerDependencies(root);
 expect(graph.dynamicModules.size).toBeGreaterThan(0);
 expect([...graph.dynamicModules].every(name=>!graph.staticModules.has(name))).toBe(true);
 expect(graph.dynamicBytes).toBeGreaterThan(500_000);
},20000);
