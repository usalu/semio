import { readFile, writeFile, mkdir } from "node:fs/promises";
import { join } from "node:path";
const ticket = import.meta.dirname;
const root = JSON.parse(await readFile(join(ticket, "🗑️generated/bim-candidate-source-1625.json"), "utf8")).root;
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🩹️ui-patch-reconciliation/";
const path = base + "🟦️.ts", helperPath = base + "mount-paint.ts";
const sha = (s: string | Uint8Array) => Bun.SHA256.hash(s, "hex");
const replace = (s: string, a: string, b: string) => { if (s.split(a).length !== 2) throw Error("Source anchor changed"); return s.replace(a,b); };
const original = await readFile(join(root,path),"utf8");
let source = 'import { bindMountPaint } from "./mount-paint.ts";\n' + original;
source = replace(source, '        const result = await this.awaitUiPatchResult(offer);', '        const acknowledgeMountPaint = bindMountPaint(this.session.mountPaintReceiver(), offer);\n        const result = await this.awaitUiPatchResult(offer);');
source = replace(source, '        assertCurrent();\n        const feedback = result.verdicts.map', '        assertCurrent();\n        acknowledgeMountPaint(result);\n        const feedback = result.verdicts.map');
const helper = await readFile(join(ticket, "bim-mount-paint.ts"),"utf8");
const out = join(ticket,"🗑️generated/bim-mount-paint-stage");
await mkdir(out,{recursive:true});
const changes = [{path,before:sha(original),after:sha(source),source:"object",stage:"host"},{path:helperPath,before:null,after:sha(helper),source:"object",stage:"host"}];
for (const [content,row] of [[source,changes[0]],[helper,changes[1]]] as const) {
  new Bun.Transpiler({loader:"ts"}).transformSync(content);
  await writeFile(join(out,row.after),content);
}
await writeFile(join(out,"review.json"),JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes},null,2)+"\n");
console.log(JSON.stringify(changes));
