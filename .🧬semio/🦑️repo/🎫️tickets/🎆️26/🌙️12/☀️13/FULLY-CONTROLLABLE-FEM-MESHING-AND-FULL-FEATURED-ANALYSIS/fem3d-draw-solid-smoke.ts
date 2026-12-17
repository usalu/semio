import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { PerspectiveCamera, Plane, Raycaster, Vector2, Vector3 } from "three";

const [dimension, address] = process.argv.slice(2);
if (dimension !== "3d" || !address) throw Error("Pass 3d and an isolated candidate URL");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || !url.port || ["6086","6087","6088","6089","6097","6098","6106","6107","6108"].includes(url.port)) throw Error("Use an isolated local candidate");
const expectedDigest=process.env.FEM_EXPECTED_DIGEST;
if (!expectedDigest || !/^[0-9a-f]{64}$/.test(expectedDigest)) throw Error("FEM_EXPECTED_DIGEST must identify the candidate component");
const root=resolve(import.meta.dir,"../../../../../../..");
const matrix=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const {chromium}=createRequire(join(matrix,"package.json"))("playwright");
const {APPS}=await import(join(matrix,"apps.mjs"));
const {Ctx}=await import(join(matrix,"lib.mjs"));
const {writeGuestTrace}=await import(join(matrix,"guest-trace.mjs"));
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"fem3d-draw-solid.json"),"utf8"));
const receipt=new URL(["🔌️plugin-modules","🏗️fem","🧾️receipt.json"].map(encodeURIComponent).join("/"),url);
async function digest() { const response=await fetch(receipt);const data=await response.json();if(!response.ok||data.wasmSha256!==expectedDigest)throw Error("The serving component does not match FEM_EXPECTED_DIGEST");return data.wasmSha256; }
const wasmSha256=await digest();
const out=join(import.meta.dir,"🗑️generated","3d-draw-solid-"+url.port);mkdirSync(out,{recursive:true});
const browser=await chromium.launch();
const ctx=new Ctx({...APPS["3d"],url:url.href},browser,{out,shots:join(out,"shots")});
const steps:string[]=[], evidence:unknown[]=[];
const surface=()=>ctx.page.locator('.semio-world-3d-host[data-surface-id*="fem3d.play.model"]').first();
const dialog=()=>ctx.page.getByRole("dialog").filter({hasText:"Extrude Drawn Footprint"});
const row=()=>ctx.page.getByRole("treeitem").filter({hasText:fixture.name});
async function preview() { const raw=await surface().getAttribute("data-engagement-preview-json");return raw?JSON.parse(raw):[]; }
async function pointCount() {return (await preview()).filter((item:{id?:string})=>item.id?.startsWith("fem3d-draft-point-")).length;}
async function waitPoints(count:number) {if(await ctx.until(async()=>await pointCount()===count,15_000,100)<0)throw Error(`Expected ${count} draft points, got ${await pointCount()}`);}
async function ensureDrawingUtility() {
  const armed = async () => JSON.parse((await surface().getAttribute("data-selection-json")) ?? "{}").activeUtility === "drawSolid";
  if (!await armed() && await ctx.util(/^Draw Solid\b/) < 0) throw Error("Draw Solid utility is unavailable");
  if (await ctx.until(armed, 15_000, 120) < 0) throw Error("The addressed Model did not arm Draw Solid");
}

async function cameraScene() {
  const [poseText,box]=await Promise.all([surface().getAttribute("data-viewport-camera-json"),surface().locator("canvas").boundingBox()]);
  if(!poseText||!box)throw Error("The live World3d camera or canvas is unavailable");
  const pose=JSON.parse(poseText);
  if(!pose.fov||(pose.projection?.kind&&pose.projection.kind!=="perspective"))throw Error("Expected a perspective camera");
  const camera=new PerspectiveCamera(pose.fov,box.width/box.height);camera.position.set(...pose.position);if(pose.up)camera.up.set(...pose.up);camera.zoom=pose.zoom;camera.lookAt(new Vector3(...pose.target));camera.updateProjectionMatrix();camera.updateMatrixWorld(true);
  return {camera,box};
}
async function drawingGeometry() {
  const {camera}=await cameraScene();const ray=new Raycaster();ray.setFromCamera(new Vector2(0,0),camera);
  const center=ray.ray.intersectPlane(new Plane(new Vector3(0,0,1),0),new Vector3());
  if(!center)throw Error("The current camera does not see Z=0");
  const scale=Math.min(1,Math.max(0.25,camera.position.distanceTo(center)*0.04));
  return (ring:number[][])=>ring.map(([x,y])=>[center.x+x*scale,center.y+y*scale] as [number,number]);
}
async function clickPoint(point:readonly [number,number],count:number) {
  const {camera,box}=await cameraScene();const screen=new Vector3(point[0],point[1],0).project(camera);
  if(Math.abs(screen.x)>0.88||Math.abs(screen.y)>0.88||Math.abs(screen.z)>1)throw Error("A fixture corner lies outside the visible camera");
  const x=box.x+(screen.x+1)*box.width/2,y=box.y+(1-screen.y)*box.height/2;
  const visible=await surface().locator("canvas").evaluate((element,[x,y])=>document.elementFromPoint(x,y)===element,[x,y]);
  if(!visible)throw Error("A drawing corner is covered by another control");
  const ray=new Raycaster();ray.setFromCamera(new Vector2((x-box.x)/box.width*2-1,1-(y-box.y)/box.height*2),camera);
  const actual=ray.ray.intersectPlane(new Plane(new Vector3(0,0,1),0),new Vector3());if(!actual)throw Error("The click ray missed the drafting plane");
  await ctx.page.mouse.click(x,y);await waitPoints(count);evidence.push({screen:[x,y],world:[actual.x,actual.y]});return [actual.x,actual.y];
}
async function setPlane(axis: "x" | "y" | "z", offset: number) {
  await ctx.modelPanel().getByRole("combobox", { name: "Plane Normal", exact: true }).selectOption(axis);
  const control = ctx.modelPanel().getByRole("spinbutton", { name: "Plane Offset (m)", exact: true });
  await control.fill(String(offset));
  await control.press("Tab");
  if (await ctx.until(async () => {
    const selection = JSON.parse((await surface().getAttribute("data-selection-json")) ?? "{}");
    return selection.pointerPlane?.axis === axis && selection.pointerPlane.coordinate === offset;
  }, 15_000, 100) < 0) throw Error(`The addressed drawing plane did not settle to ${axis}=${offset}`);
}
async function checkPlaneControl(axis: "x" | "y") {
  const { camera } = await cameraScene();
  const ray = new Raycaster();
  ray.setFromCamera(new Vector2(0, 0), camera);
  const center = ray.ray.intersectPlane(new Plane(new Vector3(0, 0, 1), 0), new Vector3());
  if (!center) throw Error("The camera cannot project the test point");
  const coordinate = Number(center[axis].toFixed(2));
  await setPlane(axis, coordinate);
  const { box } = await cameraScene();
  await ctx.page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  await waitPoints(1);
  const point = (await preview()).find((item: { id?: string }) => item.id?.startsWith("fem3d-draft-point-"));
  const expected = ray.ray.intersectPlane(new Plane(axis === "x" ? new Vector3(1, 0, 0) : new Vector3(0, 1, 0), -coordinate), new Vector3());
  if (!expected || new Vector3(...point.position).distanceTo(expected) > 1e-4) throw Error(`The ${axis} plane did not supply the exact projected point at ${coordinate}`);
  await ctx.page.keyboard.press("Escape");
  await waitPoints(0);
  await ensureDrawingUtility();
}
async function button(name:string) { const control=ctx.modelPanel().getByRole("button",{name,exact:true}).first();await control.waitFor({state:"visible",timeout:15_000});await control.click(); }
async function finishRing() {const before=JSON.stringify(await preview());await button("Finish Ring");if(await ctx.until(async()=>JSON.stringify(await preview())!==before,15_000,100)<0)throw Error("Finish Ring did not close the preview");}
async function readField(label:string,key:string) {const field=await ctx.field(label,[key]);if(!field)throw Error("Missing inspection field "+label);return ctx.readField(field);}
async function selectSolid(expectedId?:string) {
  await ctx.panel("Artifact",true);await ctx.panel("Inspection",true);
  const picked=await ctx.selectRow(new RegExp("^"+fixture.name),{group:"Solids"});const id=picked.sel?.id??(await ctx.selection()).id;
  if(!picked.ok||!id||(expectedId&&id!==expectedId))throw Error("Drawn solid identity differs: "+id);return id;
}
async function inspect(outline:number[][],hole:number[][],material:string) {
  const ring=(a:number[][],b:number[][])=>a.length===b.length&&a.every((point,i)=>point.length===2&&point.every((value,j)=>Math.abs(value-b[i][j])<1e-5));
  const check=async()=>{
    const [outlineRaw,holesRaw,axis,height,layers,mesh,assigned]=await Promise.all([readField("Outline","solid.outline"),readField("Holes","solid.holes"),readField("Axis","solid.axis"),readField("Height","solid.height"),readField("Layers","solid.layers"),readField("Mesh Size","solid.mesh-size"),readField("Material","solid.material")]);
    const holes=JSON.parse(holesRaw);return ring(JSON.parse(outlineRaw),outline)&&holes.length===1&&ring(holes[0],hole)&&String(axis).toLowerCase()==="z"&&Number(height)===fixture.height&&Number(layers)===fixture.layers&&Number(mesh)===fixture.meshSize&&assigned===material;
  };
  if(await ctx.until(check,20_000,120)<0)throw Error("The solid did not retain the drawn outline, opening, axis and properties");
}
async function history(action:"Undo"|"Redo") {await ctx.panel("History",true);await ctx.historyPanel().getByRole("button",{name:action,exact:true}).first().click();await ctx.panel("History",false);await ctx.panel("Artifact",true);}

try {
  await ctx.init();await ctx.boot(90_000);
  const materialRow=await ctx.selectRow(APPS["3d"].rows.material,{group:"Materials"});const materialId=materialRow.sel?.id??(await ctx.selection()).id;
  if(!materialRow.ok||!materialId)throw Error("Could not select the material");
  const material=await readField("Name","material.name");
  await ensureDrawingUtility();
  await checkPlaneControl("x");
  await checkPlaneControl("y");
  await setPlane("z", 0);
  steps.push("Plane controls project an actual viewport click onto both alternate drawing planes");
  const map=await drawingGeometry();const outline=map(fixture.outline),hole=map(fixture.opening);
  await clickPoint([outline[0][0]*0.75+outline[1][0]*0.25,outline[0][1]*0.75+outline[1][1]*0.25],1);await clickPoint([outline[0][0]*0.25+outline[1][0]*0.75,outline[0][1]*0.25+outline[1][1]*0.75],2);
  await ctx.page.keyboard.press("Escape");await waitPoints(0);if(await dialog().count()||await row().count())throw Error("Escape published a partial solid");
  await ensureDrawingUtility();
  const authoredOutline=[];for(const point of outline)authoredOutline.push(await clickPoint(point,authoredOutline.length+1));await finishRing();
  const authoredHole=[];for(const point of hole)authoredHole.push(await clickPoint(point,authoredOutline.length+authoredHole.length+1));await finishRing();await button("Finish Solid");
  await dialog().waitFor({state:"visible",timeout:15_000});
  await dialog().getByRole("textbox",{name:"Name",exact:true}).fill(fixture.name);
  await dialog().getByRole("textbox",{name:"Material",exact:true}).fill(materialId);
  for(const [label,value] of [["Height (m)",fixture.height],["Layers",fixture.layers],["Mesh Size (m)",fixture.meshSize]] as const)await dialog().getByRole("spinbutton",{name:label,exact:true}).fill(String(value));
  await dialog().getByRole("button",{name:"Add Solid",exact:true}).click();await dialog().waitFor({state:"hidden",timeout:20_000});
  const id=await selectSolid();await inspect(authoredOutline,authoredHole,material);steps.push("Escape discarded a partial draft; outline and opening produced the exact addressed solid");
  await history("Undo");if(await ctx.until(async()=>await row().count()===0,20_000,120)<0)throw Error("Undo did not remove the drawn solid");
  await history("Redo");await selectSolid(id);await inspect(authoredOutline,authoredHole,material);steps.push("Undo removed it and Redo restored the same identity and geometry");
  await digest();writeFileSync(join(out,"report.json"),JSON.stringify({ok:true,wasmSha256,id,steps,evidence},null,2));console.log("PASS "+steps.join(" · "));
} catch(error) {
  writeFileSync(join(out,"report.json"),JSON.stringify({ok:false,wasmSha256,steps,evidence,error:String(error),console:ctx.consoleSince(0)},null,2));
  if(process.env.FEM_GUEST_TRACE==="1")await writeGuestTrace(ctx.page,join(out,"guest-trace.json")).catch(()=>undefined);
  await ctx.shot("3d-draw-solid-failure").catch(()=>undefined);throw error;
} finally { await browser.close(); }
