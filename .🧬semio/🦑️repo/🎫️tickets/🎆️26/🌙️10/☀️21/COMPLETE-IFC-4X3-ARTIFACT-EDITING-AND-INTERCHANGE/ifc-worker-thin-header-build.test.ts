/** 🧪 Keeps native geometry outside the STEP header worker bootstrap. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {inspectIfcWorkerDependencies} from "./ifc-worker-deferred-build-graph.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
test.if(!!process.env.IFC_POC_TEST_DIR)("detect-ready and STEP header detection load a small worker entry",async()=>{
 const root=resolve(process.env.IFC_POC_TEST_DIR!);
 await readPinnedStandaloneIfcSite(root,process.env.IFC_POC_TEST_MANIFEST!);
 const graph=await inspectIfcWorkerDependencies(root);
 expect(graph.staticBytes).toBeLessThan(500_000);
 expect(graph.dynamicModules.size).toBeGreaterThanOrEqual(2);
 expect([...graph.dynamicModules].every(name=>!graph.staticModules.has(name))).toBe(true);
});
