/** 👟 Identify the shapes that determine the rear edge during a walking clip. */
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const staffage = resolve(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string) => import(pathToFileURL(join(staffage, path)).href);
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const options = new Map<string,string>();
for (let i=2; i<process.argv.length; i+=2) options.set(process.argv[i]!,process.argv[i+1]!);
const slug=options.get("--asset")!;
const denominator=Number(options.get("--scale"));
const {loaded}=await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT,undefined,new Set([slug]));
const {asset,categoryFolder,folder}=loaded[0];
const style=(await loadStyles(DEFAULT_CATALOG_ROOT)).find((entry:any)=>entry.style.id==="aquarell").style;
const {rendition}=await readRendition(categoryFolder,folder,style.id,DEFAULT_CATALOG_ROOT);
const query={kind:"clip",clip:options.get("--clip"),timeS:Number(options.get("--t"))};
const selector={kind:"scale",scale:{denominator}};
const state=evaluate(asset,query,selector,{style,rendition});
const real=evaluate(asset,query,selector);
const far = options.get("--edge") === "max";
for (const [label, evaluated] of [["aquarell",state],["realistic",real]]) {
  const edges=evaluated.shapes.elevation.filter((s:any)=>s.shape.role!=="ground").map((s:any)=>[s.shape.id,s.shape.bone,(far ? Math.max : Math.min)(...s.rings.flat().map((p:any)=>p.x))]);
  console.log(label,edges.sort((a:any,b:any)=>far ? b[2]-a[2] : a[2]-b[2]).slice(0,6));
}
