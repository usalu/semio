import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Page } from "playwright";
import { Vector3, type BufferGeometry, type Object3D } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { modelGlbStepsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";

globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
const ticket = dirname(fileURLToPath(import.meta.url));
const source = readFileSync(join(ticket, "🧪️smoke-triangle.obj"));
const target = [[0,0,0],[2,0,0],[0,1,0]].map(row => row.join(",")).sort();
function containsTriangle(root: Object3D): boolean {
  root.updateMatrixWorld(true);
  let found = false;
  root.traverse((object) => {
    const geometry = (object as Object3D & { isMesh?: boolean; geometry?: BufferGeometry }).geometry;
    if (!(object as Object3D & { isMesh?: boolean }).isMesh || !geometry) return;
    const position = geometry.getAttribute("position"), index = geometry.getIndex();
    if (!position) return;
    const count = index?.count ?? position.count;
    for (let at=0; at+2<count; at+=3) {
      const vertices = Array.from({length:3},(_,i) => {
        const vertex = index ? index.getX(at+i) : at+i;
        return new Vector3().fromBufferAttribute(position,vertex).applyMatrix4(object.matrixWorld).toArray().map(value => Math.abs(value)<1e-6 ? 0 : Math.round(value*1e6)/1e6).join(",");
      }).sort();
      if (vertices.join("|") === target.join("|")) found=true;
    }
  });
  return found;
}
async function check(format: "glb" | "obj", bytes: Buffer): Promise<void> {
  assert.ok(bytes.length > 0);
  const root = format === "glb" ? (await new GLTFLoader().parseAsync(Uint8Array.from(bytes).buffer, "")).scene : new OBJLoader().parse(bytes.toString("utf8"));
  assert.ok(containsTriangle(root), `${format}: exported geometry does not contain the imported local triangle`);
}
async function menu(page: Page, item: RegExp): Promise<void> {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  await page.getByRole("menuitem", { name: item }).first().click();
}
if (process.argv[2] === "--self-check") {
  await check("obj",source);
  const steps=modelGlbStepsV1("triangle.obj","",Uint8Array.from(source),1_000_000); let result=steps.next(); while(!result.done)result=steps.next();
  await check("glb",Buffer.from(result.value));
  await assert.rejects(check("obj",Buffer.from("v 9 9 9\nv 10 9 9\nv 9 10 9\nf 1 2 3\n")));
  console.log("offline mesh export geometry oracle passed; no browser execution"); process.exit(0);
}
assert.equal(process.env.SEMIO_OFFLINE_MESH_EXPORT,"1","set SEMIO_OFFLINE_MESH_EXPORT=1 to run this optional mounted probe");
const origin=new URL(process.argv[2] ?? "");
assert.ok(["localhost","127.0.0.1","[::1]"].includes(origin.hostname));
const browser=await chromium.launch({channel:process.argv[3]});
const context=await browser.newContext({locale:"en-US",viewport:{width:1440,height:900},acceptDownloads:true});
try {
 const page=await context.newPage();
 const response=await page.goto(new URL("/block3d/",origin).href); assert.ok(response?.ok());
 await page.locator("html[data-semio-os-ready]").waitFor({state:"attached",timeout:45_000});
 await page.locator("[data-semio-document-switch]").waitFor({state:"hidden",timeout:45_000});
 const selector='[data-surface-id="window:block3d-world"]'; const world=page.locator(`${selector}:visible`).first();
 await world.locator("canvas").first().waitFor({timeout:45_000});
 const baseline = await world.evaluate(node => JSON.parse(node.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[]);
 const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
 await menu(page, /Import Mesh…/u);
 await (await chooser).setFiles(join(ticket, "🧪️smoke-triangle.obj"));
 const imported = await page.waitForFunction(({ selector, old }) => {
   const node = document.querySelector(selector);
   const meshes = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[];
   const instances = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string }[];
   const mesh = meshes.find(entry => entry.url.startsWith("data:model/gltf-binary;base64,") && !old.includes(entry.url));
   return mesh && instances.find(instance => instance.meshId === mesh.id)?.id;
 }, { selector, old: baseline.map(mesh => mesh.url) }, { timeout: 45_000 });
 const id = await imported.jsonValue();
 assert.ok(typeof id === "string" && id.length > 0);
 await context.setOffline(true);
 assert.equal(await page.evaluate(()=>navigator.onLine),false,"browser must be offline before first export");
 try {
  for(const format of ["glb","obj"] as const){
   await menu(page,/Export Mesh or Block File…/u);
   await page.getByRole("combobox",{name:/format/iu}).first().click();
   await page.getByRole("option",{name:new RegExp(`^${format}\\b`,"i")}).first().click();
   const download=page.waitForEvent("download",{timeout:60_000});
   await page.getByRole("button",{name:/^(Export|Run|Apply|Execute)/u}).last().click();
   const file=await download; assert.equal(await file.failure(),null);
   const stream=await file.createReadStream(); assert.ok(stream);
   const chunks:Buffer[]=[]; for await(const chunk of stream)chunks.push(Buffer.from(chunk));
   await check(format,Buffer.concat(chunks));
   console.log(`offline ${format.toUpperCase()} export contains the imported triangle`);
  }
 } finally { await context.setOffline(false); }
} finally { await context.close(); await browser.close(); }
