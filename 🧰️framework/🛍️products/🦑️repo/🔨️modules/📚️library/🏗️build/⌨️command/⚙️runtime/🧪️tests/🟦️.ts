/** 🔗️ Law: every member the runtime reads off an inline `(await import("…")).name` is exported by the module that specifier resolves to from the runtime's own directory (a specifier one level too far up once resolved to another selection module, so the call died as "is not a function" inside the captured source).
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const file=resolve(dirname(fileURLToPath(import.meta.url)),"..","🟦️.ts"),pairs=[...readFileSync(file,"utf8").matchAll(/\(await import\("(\.[^"]+)"\)\)\.([A-Za-z0-9_$]+)/gu)].map(([,specifier,name])=>({specifier:specifier!,name:name!}));

test("the runtime reads at least the graph-reading predicate off its selection module",()=>{
 expect(pairs).toContainEqual({specifier:"../🧭️selection/🟦️.ts",name:"repositoryCommandReadsGraphV1"});
});

for(const {specifier,name} of pairs)test(`${name} is exported by ${specifier}`,async()=>{
 const loaded=await import(pathToFileURL(resolve(dirname(file),specifier)).href) as Record<string,unknown>;
 expect(loaded[name],`${specifier} exports ${name}`).toBeDefined();
});
