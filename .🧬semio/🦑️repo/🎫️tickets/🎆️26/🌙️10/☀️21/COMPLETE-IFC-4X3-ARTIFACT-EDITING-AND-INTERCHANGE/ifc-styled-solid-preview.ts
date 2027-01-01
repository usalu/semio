/** 🎨 Projects a certified solid's unambiguous native surface appearance. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {placedMappedSolidPreview} from "./ifc-placed-mapped-solid-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(appPath);
const worldPath=resolve(directory,"../🚪️io/geometry/authored-solid-world.ts");
const typePath=resolve(directory,"../🚪️io/geometry/certified-type-solid.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🖌️ Preserves originally authored color and opacity on the two verified shell previews. */
export async function styledSolidPreview(){
 const {updates}=await placedMappedSolidPreview();
 let world=updates.get(worldPath)!;
 world=once(world,"  for (const id of [productId, representation.id, item.id, ...identity]) {",`  const appearance = graph.directStyle(item.id);
  if (appearance.kind === "unsupported" || !graph.indexedColoursFor(item.id).next().done) throw Error("ifc.brep.cap-style");
  for (const id of [productId, representation.id, ...identity]) {`);
 world=once(world,'    scale, transform: Object.freeze(transform), style: "declared-shell-neutral" as const,',
  `    scale, transform: Object.freeze(transform), style: appearance.kind === "color" ? "declared-shell-color" as const : "declared-shell-neutral" as const,
    representationItem: graph.ref(items[0]).id,
    ...(appearance.kind === "color" ? {rgba:appearance.rgba} : {}),`);
 updates.set(worldPath,world);

 let type=updates.get(typePath)!;
 type=once(type,` const meshes=[...(baseline.artifact??[])],resolved=new Set<typeof eligible[number]>();`,
  ` const meshes=[...(baseline.artifact??[])],resolved=new Set<typeof eligible[number]>();
 const styleDiagnostics:Preview["diagnostics"]=[];`);
 type=once(type,`   const mesh={entityId:item,typeId,mapId:map,mappingOrigin:leaf.mappingOrigin,name:type.name,positions,indices};`,`   const entry=graph.lookup(leaf.representationId),items=entry?.args[3],appearance=graph.directStyle(item);
   const directlyRepresented=items?.kind==="aggregate"&&items.value.length===1&&items.value[0]?.kind==="reference"&&items.value[0].value===item;
   const exclusive=[typeId,map,leaf.representationId,...proof.faces].every(id=>graph.directStyle(id).kind==="none"&&graph.indexedColoursFor(id).next().done);
   const usable=appearance.kind==="color"&&directlyRepresented&&exclusive&&graph.indexedColoursFor(item).next().done;
   const mesh={entityId:item,typeId,mapId:map,mappingOrigin:leaf.mappingOrigin,name:type.name,positions,indices,...(usable?{rgba:appearance.rgba}:{})};
   if((appearance.kind!=="none"&&!usable)||!exclusive||!graph.indexedColoursFor(item).next().done){
    styleDiagnostics.push({code:"geometry.type-style-unsupported",severity:"warning",
     message:"The certified shell uses a neutral appearance because its authored style is ambiguous or unsupported.",entityIds:[typeId,map,item]});
   }`);
 type=once(type,'diagnostics:baseline.diagnostics.filter(finding=>!resolved.has(finding))',
  'diagnostics:[...baseline.diagnostics.filter(finding=>!resolved.has(finding)),...styleDiagnostics]');
 updates.set(typePath,type);

 let app=updates.get(appPath)!;
 app=once(app,`    meshes.push({entityId:item,productId:product,name:name.name,positions:proof.positions.map(point=>[...point]),indices:proof.triangles.flat()});
    resolved.add(finding);already.add(product);`,`    meshes.push({entityId:item,productId:product,name:name.name,positions:proof.positions.map(point=>[...point]),indices:proof.triangles.flat(),...(proof.rgba?{rgba:proof.rgba}:{})});
    if(proof.rgba)for(const issue of geometry.diagnostics){
     if(issue.code==="geometry.style-unsupported"&&issue.entityIds.length===2&&issue.entityIds[0]===product&&issue.entityIds[1]===proof.representationItem)resolved.add(issue);
    }
    resolved.add(finding);already.add(product);`);
 updates.set(appPath,app);

 const plan=Array.from(updates,([file,after])=>{
  const before=readR372Ordinary(file);
  return {file:relative(process.cwd(),file),before:before===undefined?null:hash(before),after:hash(after),bytes:Buffer.byteLength(after)};
 }).filter(row=>row.before!==row.after);
 return {updates,plan};
}

if(import.meta.main){
 const {updates,plan}=await styledSolidPreview();
 await standaloneReleaseCommand({
  app:appPath,html:resolve(directory,"index.html"),build:resolve(directory,"build.ts"),scope:"ifc-standalone-styled-solid-preview",
  updates,plan,planFile:"ifc-standalone-r382-plan.json",
 });
}
