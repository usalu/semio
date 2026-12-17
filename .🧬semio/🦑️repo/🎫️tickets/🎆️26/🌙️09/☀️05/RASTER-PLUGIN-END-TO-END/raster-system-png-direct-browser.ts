import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dir,target=join(root,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8"),stage=await readFile(join(root,"raster-system-png-browser-stage.ts"),"utf8");
const start=stage.indexOf('    const paged=');assert(start>=0,"System PNG fixture anchor changed");
stage=stage.slice(start).replaceAll('before.info.','hidden.info.').replace('Incoming PNG, rather than the retained crop, supplied the current layer','Incoming PNG dimensions match the current layer').replace('PNG clipboard MIME event superseded retained Copy and passed current-document Paste','PNG clipboard MIME event passed current-document Paste').replace('assert.deepEqual((await png(page)).data,hidden);','assert.deepEqual((await png(page)).data,hidden.data);assert.deepEqual(JSON.parse((await surface.getAttribute("data-layers-json"))??"[]").map((x:any)=>x.id),originalIds);').replace('const expected=Buffer.alloc(hidden.length);','const expected=Buffer.alloc(hidden.data.length);');
const pre='  {\n    const surface=page.locator(composite).first();\n    const editor=surface.getByRole("application",{name:"Image editor"});\n    const hidden=await png(page);\n    assert.deepEqual([hidden.info.width,hidden.info.height],[512,512]);\n    assert.equal(hidden.data.some((byte:number)=>byte!==0),false,"Empty document must be transparent");\n    const originalIds=JSON.parse((await surface.getAttribute("data-layers-json"))??"[]").map((x:any)=>x.id);\n';
assert(!stage.includes('before.info.'),'Direct stage must use its own baseline');
const anchor='  console.log("[STAGE] empty example applied; importing PNG");';assert.equal(source.split(anchor).length,2,"Empty document hook changed");source=source.replace(anchor,pre+stage+'\n'+anchor);
const initial='    await panel.click();\n  }\n  const canvasWitness';assert.equal(source.split(initial).length,2,"Initial Artifact hook changed");source=source.replace(initial,'    if (await panel.getAttribute("data-active") !== "true" || !(await row.isVisible())) await panel.click();\n  }\n  const canvasWitness');
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[DIRECT SYSTEM PNG] anchors and syntax verified");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass candidate URL");process.env.RASTER_SYSTEM_PNG_PAGED="1";
await plugin({name:"raster-direct-system-png",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
