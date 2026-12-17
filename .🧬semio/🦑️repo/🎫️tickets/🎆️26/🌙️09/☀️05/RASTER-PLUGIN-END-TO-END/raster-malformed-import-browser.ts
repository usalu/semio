import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dir,target=join(root,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const stage=await readFile(join(root,"raster-malformed-import-stage.ts"),"utf8");
const anchor='  await imported.panel.click();\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {';
assert.equal(source.split(anchor).length,2,"Imported layer hook changed");
source=source.replace(anchor,'  await imported.panel.click();\n'+stage+'\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {');
if(process.env.RASTER_SKIP_ACTIVE_ARTIFACT_CLICK === "1") {
  const initial='    await panel.click();\n  }\n  const canvasWitness';
  assert.equal(source.split(initial).length,2,"Initial Artifact hook changed");
  source=source.replace(initial,'    if (await panel.getAttribute("data-active") !== "true" || !(await row.isVisible())) await panel.click();\n  }\n  const canvasWitness');
  source=source.replace('  await imported.panel.click();','  if (await imported.panel.getAttribute("data-active") !== "true" || !(await imported.row.isVisible())) await imported.panel.click();');
}
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[MALFORMED IMPORT] anchors and syntax verified");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass candidate URL");
await plugin({name:"raster-malformed-import",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
