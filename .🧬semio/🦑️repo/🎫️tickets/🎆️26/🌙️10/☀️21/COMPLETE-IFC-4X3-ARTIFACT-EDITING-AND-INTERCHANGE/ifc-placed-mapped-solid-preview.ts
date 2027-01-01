/** 🌐 Applies the existing native representation cursor to certified placed AdvancedBreps. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {planarConvexPreview} from "./ifc-planar-convex-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath);
const worldPath=resolve(directory,"../🚪️io/geometry/authored-solid-world.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪞 Uses the authored mapping frame and preserves outward winding under reflection. */
export async function placedMappedSolidPreview(){
 const {updates}=await planarConvexPreview();
 let text=updates.get(worldPath)!;
 text=once(text,'import { certifyIfcPreviewSolid } from "./closed-solid-preview.ts";',`import { certifyIfcPreviewSolid } from "./closed-solid-preview.ts";
import { IfcRepresentationCursor } from "./mapping.ts";
import { ifcMatrixOrientation } from "../orientation.ts";
import { IfcStepError, runIfcIoSteps } from "../control.ts";`);
 const from='    const mapped=linked(items[0],"IFCMAPPEDITEM",2),map=linked(mapped.args[0],"IFCREPRESENTATIONMAP",2),target=';
 const to='    if(graph.snapshot.entities.length>4096)throw Error("ifc.brep.cap-mapping");';
 const start=text.indexOf(from),end=text.indexOf(to,start);
 assert.ok(start>=0&&end>start);
 text=text.slice(0,start)+`    const mapped=linked(items[0],"IFCMAPPEDITEM",2);
    const map=linked(mapped.args[0],"IFCREPRESENTATIONMAP",2);
    const sourceRep=linked(map.args[1],"IFCSHAPEREPRESENTATION",4);
    if(ifcText(sourceRep.args[1])!=="Body"||ifcText(sourceRep.args[2])!=="AdvancedBrep"||
      sourceRep.args[0]?.kind!=="reference"||representation.args[0]?.kind!=="reference"||
      sourceRep.args[0].value!==representation.args[0].value||ifcAggregate(sourceRep.args[3]).length!==1||
      graph.directStyle(sourceRep.id).kind!=="none"||!graph.indexedColoursFor(sourceRep.id).next().done)throw Error("ifc.brep.cap-mapping");
`+text.slice(end);
 text=once(text,`  const transform = ifcMultiply(graph.axis(context.args[4]), placementMatrix);
  const [a, b, c, , d, e, f, , g, h, i] = transform;
  const determinant = a * (e * i - f * h) - d * (b * i - c * h) + g * (b * f - c * e);
  if (!transform.every(Number.isFinite) || !(determinant > 0) || !Number.isFinite(determinant)) throw Error("ifc.brep.cap-placement");`,`  const direct = ifcMultiply(graph.axis(context.args[4]), placementMatrix);
  const cursor = new IfcRepresentationCursor(graph, items, direct, Math.min(control.maxDepth ?? 32, 32), Math.min(control.maxValues ?? 65536, 65536));
  const nextLeaf = async () => {
    try { return await runIfcIoSteps(cursor.nextSteps(), control, "certified-solid-map"); }
    catch (error) {
      guard();
      if (error instanceof IfcStepError && error.code !== "io.cancelled") throw new Error("ifc.brep.cap-mapping", {cause:error});
      throw error;
    }
  };
  const leaf = await nextLeaf();
  guard();
  if (leaf?.item.id !== item.id || await nextLeaf()) throw Error("ifc.brep.cap-mapping");
  guard();
  const transform = leaf.world, orientation = ifcMatrixOrientation(transform);
  if (!orientation) throw Error("ifc.brep.cap-placement");
  const [a, b, c, , d, e, f, , g, h, i] = transform;`);
 text=once(text,'if (!(agreement > 0) || !Number.isFinite(agreement))','if (!(agreement * orientation > 0) || !Number.isFinite(agreement))');
 text=once(text,'cap.triangles.map(triangle => Object.freeze(triangle))','cap.triangles.map(([a,b,c]) => Object.freeze(orientation < 0 ? [a,c,b] : [a,b,c]))');
 updates.set(worldPath,text);
 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await placedMappedSolidPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-mapped-solid-preview",
  updates,plan,planFile:"ifc-standalone-r381-plan.json",
 });
}
