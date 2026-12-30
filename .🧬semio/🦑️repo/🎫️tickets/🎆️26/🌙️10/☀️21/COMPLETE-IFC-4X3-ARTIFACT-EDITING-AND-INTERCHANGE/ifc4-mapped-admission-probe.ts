import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any");
const { Ifc4GeometryGraph } = await import(resolve(root, "🧬️schema/📐️geometry/📖️reader/🟦️.ts"));
const text = await readFile(resolve(root, "🧪️tests/🧫️fixtures/🏢️nakagin-capsule-tower/🏢️nakagin-capsule-tower.ifc"), "utf8");
const prototype = Ifc4GeometryGraph.prototype, original = prototype.entity;
let reads = 0;
prototype.entity = function(index: number) { reads++; return original.call(this, index); };
const scope = globalThis as any, messages: any[] = [];
scope.postMessage = (message: any) => messages.push(message);
await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts"));
for (let run = 0; run < 2; run++) {
 reads = 0; messages.length = 0;
 const start = performance.now();
 await scope.onmessage({data: {kind: "open", edition: "IFC4", source: new Blob([text]), preview: true, replay: []}});
 const opened = messages.find(message => message.kind === "opened");
 if (!opened) throw Error(JSON.stringify(messages));
 console.log(JSON.stringify({run, reads, milliseconds: performance.now() - start, metresPerUnit: opened.preview.metresPerUnit ?? null, meshes: opened.preview.meshes.length}));
}
prototype.entity = original;
process.exit(0);
