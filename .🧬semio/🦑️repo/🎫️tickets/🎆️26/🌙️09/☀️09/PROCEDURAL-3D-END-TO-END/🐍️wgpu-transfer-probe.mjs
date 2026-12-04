/** 🚪️ Proves an exported WGPU preview survives its real picker and a browser reload. */
import { chromium } from "playwright";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { ORACLES, gradeImportedPreview } from "./🐍️example-oracle.mjs";
import { liveMeshSurfaces, parseWorld3dTraces, publishedExampleEvidence } from "./🐍️wgpu-journey-contract.mjs";
import { stlEvidence } from "./🔍️wgpu-transfer-evidence.mjs";

const url = process.env.SEMIO_PROBE_URL;
const out = join(import.meta.dir, "🗑️generated", process.env.SEMIO_PROBE_OUT);
const oracle = ORACLES["hexagonal-mushroom-column"];
const lines = [], errors = [], detail = {};
const browser = await chromium.launch({headless:true, args:["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--js-flags=--max-old-space-size=1024"]});
const page = await browser.newPage({viewport:{width:1440,height:900}, acceptDownloads:true});
await page.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
page.on("console", message => lines.push(message.text().slice(0, 256000)));
page.on("pageerror", error => errors.push(String(error)));
const pump = async ms => { const end=Date.now()+ms; let i=0; while(Date.now()<end) { await page.waitForTimeout(180); await page.mouse.move(3+(i++%2),3); } };
const wait = async (fn, ms=90000) => { const end=Date.now()+ms; do { const value=await fn(); if(value) return value; await pump(500); } while(Date.now()<end); throw Error("Timed out waiting for current mounted evidence"); };
const snapshot = async mark => {
  const data = await page.evaluate(async () => {
    try {
      const beacon=globalThis.semioWgpuIntrospection;
      const root=JSON.parse(await beacon.dumpStructure());
      const stats=JSON.parse(await beacon.dumpFrameStats("procedural-preview"));
      const meshes=JSON.parse(await beacon.dumpMeshStats("procedural-preview"));
      return {ids:root.windowIds, stats, meshes, alert:document.querySelector('[role="alert"]')?.textContent?.trim() || null};
    } catch { return null; }
  });
  if (!data || !Array.isArray(data.ids) || !data.ids.includes("procedural-preview") || data.alert) return null;
  const live=liveMeshSurfaces(parseWorld3dTraces(lines,mark),data.ids,{"procedural-preview":data.stats}).some(row=>row.surface==="procedural-preview");
  const surface=(data.meshes?.surfaces ?? []).find(row=>row.surfaceId==="procedural-preview");
  return live && surface ? {surface, meshes:data.meshes} : null;
};
const imported = async mark => {
  const sample=await snapshot(mark);
  const graph=lines.slice(mark).filter(line=>line.includes("wgpu node-graph geometry surface=procedural-main")).at(-1) ?? "";
  const graphOk=["imported-source","imported-geometry","imported-preview"].every(id=>graph.includes(`"${id}"`));
  const mesh=sample?.surface?.meshes?.find(row=>row.id?.startsWith("eval-imported-geometry@"));
  const preview=mesh && {id:mesh.id,triangles:mesh.indices/3,bounds:mesh.bboxMin && mesh.bboxMax ? {min:mesh.bboxMin,max:mesh.bboxMax}:null};
  const geometry=gradeImportedPreview(preview,detail.sourceBounds,oracle.deliveryBoundingBoxTolerance);
  return sample && graphOk && geometry.ok ? {graph:true,drawn:true,geometry,preview} : null;
};
const chord = async keys => { await page.mouse.move(720,500); await page.keyboard.press(keys); await pump(500); };
const mod=process.platform === "darwin" ? "Meta" : "Control";
let ok=false;
try {
  const mark=lines.length;
  await page.goto(url,{waitUntil:"domcontentloaded"});
  const source=await wait(async()=>{ const s=await snapshot(mark); return s && publishedExampleEvidence(oracle,s.meshes,"procedural-preview").ok ? s : null; },300000);
  detail.source=publishedExampleEvidence(oracle,source.meshes,"procedural-preview");
  detail.sourceBounds={min:source.surface.bboxMin,max:source.surface.bboxMax};
  await chord(`${mod}+Shift+E`);
  const downloadPromise=page.waitForEvent("download",{timeout:90000});
  await chord(`${mod}+Shift+E`);
  const pumping=pump(10000);
  const download=await downloadPromise;
  const saved=join(out,"export.stl");
  await download.saveAs(saved); await pumping;
  if (!/\.stl$/i.test(download.suggestedFilename())) throw Error("Export did not produce STL");
  const bytes=readFileSync(saved);
  detail.export={...stlEvidence(bytes,detail.sourceBounds,oracle.deliveryBoundingBoxTolerance),sha256:createHash("sha256").update(bytes).digest("hex")};
  const importMark=lines.length;
  const chooserPromise=page.waitForEvent("filechooser",{timeout:90000});
  await chord(`${mod}+O`);
  const chooser=await chooserPromise;
  await chooser.setFiles(saved);
  detail.import={picker:true,...await wait(()=>imported(importMark))};
  const newDocument = page.waitForEvent("framenavigated", frame => frame === page.mainFrame()).then(() => lines.length);
  const [reloadMark] = await Promise.all([newDocument, page.reload({waitUntil:"domcontentloaded"})]);
  detail.reload={booted:true,...await wait(()=>imported(reloadMark),180000)};
  ok=errors.length===0;
} catch(error) { detail.failure=String(error); }
finally {
  writeFileSync(join(out,"results.json"),JSON.stringify({url,ok,errors,detail},null,2));
  writeFileSync(join(out,"console.txt"),lines.join("\n"));
  await browser.close();
}
if (!ok) process.exitCode=1;
