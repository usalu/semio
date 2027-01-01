/** 🧰 Projects multiple authored solids as one atomic native Body preview. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar} from "./ifc-r396-combined.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),app=resolve(geometry,"../../🧪️prototype/app.ts");
const placed=resolve(geometry,"certified-placed-preview.ts"),world=resolve(geometry,"authored-solid-world.ts");
const prior=new Map([[placed,"066571bcf22903f2182d4d2e420a30e7dd860be4dbf654fbb9dc2f2551ff4cd7"],[world,"e95ace087ba46467d5ea5d6c03a191289d74d448272d8fc7c7cc0bc3d48fc607"]]);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪢 Keeps native direct Body leaf identity, placement and resource accounting aligned. */
export async function multiBodyUpdates(){
 const updates=new Map<string,string>();
 for(const [path,pin] of prior){
  const source=await Bun.file(path).text();
  assert.equal(hash(source),pin,path);
  updates.set(path,source);
 }
 let authored=updates.get(world)!;
 authored=once(authored," async function project(productId:bigint){"," async function project(productId:bigint,itemId?:bigint){");
 authored=once(authored," const proofs=new Map<bigint,ReturnType<typeof certify>>();",
  " const proofs=new Map<bigint,ReturnType<typeof certify>>();\n const directOwners=new Set<bigint>();");
 authored=once(authored,'  if(ifcText(representation.args[2])==="AdvancedBrep"){\n    if(graph.snapshot.entities.length>',
  '  if(ifcText(representation.args[2])==="AdvancedBrep"){\n   if(!directOwners.has(productId)){\n    if(graph.snapshot.entities.length>');
 authored=once(authored,`  if (ifcText(representation.args[1]) !== "Body" || items.length !== 1) throw Error("ifc.brep.cap-owner");
  let item;`,`  if (ifcText(representation.args[1]) !== "Body" || !items.length || items.length>8) throw Error("ifc.brep.cap-owner");
  let item,roots=items;`);
 authored=once(authored,'item=solidItem(items[0]);',`
    directOwners.add(productId);
   }
    const direct=items.map(solidItem);
    if(new Set(direct.map(entity=>entity.id)).size!==direct.length)throw Error("ifc.brep.cap-owner");
    const slot=itemId===undefined?(direct.length===1?0:-1):direct.findIndex(entity=>entity.id===itemId);
    if(slot<0)throw Error("ifc.brep.cap-owner");
    item=direct[slot]!;
    roots=[items[slot]!];`);
 authored=once(authored,'  else if(ifcText(representation.args[2])==="MappedRepresentation"){','  else if(ifcText(representation.args[2])==="MappedRepresentation"&&items.length===1){');
 authored=once(authored,'  const shell = linked(item.args[0], "IFCCLOSEDSHELL", 1);','  if(itemId!==undefined&&item.id!==itemId)throw Error("ifc.brep.cap-owner");\n  const shell = linked(item.args[0], "IFCCLOSEDSHELL", 1);');
 authored=once(authored,'new IfcRepresentationCursor(graph, items, direct,','new IfcRepresentationCursor(graph, roots, direct,');
 authored=once(authored,'    representationItem: graph.ref(items[0]).id,','    representationItem: graph.ref(roots[0]).id, bodyItems:items.length,');
 updates.set(world,authored);
 let native=updates.get(placed)!;
 const start=native.indexOf("\n  const meshes=[")+1,end=native.indexOf("\n  return resolved.size?",start);
 assert.ok(start>0&&end>start);
 native=native.slice(0,start)+`  const meshes=[...(geometry.artifact??[])],already=new Set(meshes.map(mesh=>mesh.productId)),resolved=new Set<IfcExchangeDiagnostic>();
 const bodies=new Map<bigint,IfcExchangeDiagnostic[]>();
 for(const finding of missing){
  const [product]=finding.entityIds;
  if(product===undefined||already.has(product))continue;
  const rows=bodies.get(product)??[];
  rows.push(finding);bodies.set(product,rows);
 }
 let remaining=(control.maxValues??10_000_000)-meshes.reduce((sum,mesh)=>sum+certifiedMeshValues(mesh),0);
 for(const [product,findings] of bodies){
  const name=snapshot.entities.find(entity=>entity.id===product);
  if(!name||new Set(findings.map(row=>row.entityIds[1])).size!==findings.length)continue;
  const previews:{mesh:IfcTriangleMesh;representationItem:bigint}[]=[];
  let values=0;
  try{
   for(const finding of findings){
    const item=finding.entityIds[1]!;
    const proof=await sourceProof.project(product,item);
    if(proof.product!==product||proof.item!==item||proof.bodyItems!==findings.length)break;
    const mesh:IfcTriangleMesh={entityId:item,productId:product,name:ifcText(name.args[2]),positions:proof.positions.map(point=>[...point]),indices:proof.triangles.flat(),
     ...(proof.rgba?{rgba:proof.rgba}:{}),...(proof.faceRgba?{faceRgba:proof.faceRgba}:{})};
    values+=certifiedMeshValues(mesh);
    if(values>remaining)break;
    previews.push({mesh,representationItem:proof.representationItem});
   }
  }catch(error){control.signal.throwIfAborted();if(!(error instanceof Error)||!error.message.startsWith("ifc.brep."))throw error;}
  if(previews.length!==findings.length)continue;
  remaining-=values;
  for(const finding of findings)resolved.add(finding);
  for(const {mesh,representationItem} of previews){
   meshes.push(mesh);
   if(mesh.rgba||mesh.faceRgba)for(const issue of geometry.diagnostics){
    if(issue.code==="geometry.style-unsupported"&&issue.entityIds.length===2&&issue.entityIds[0]===product&&issue.entityIds[1]===representationItem)resolved.add(issue);
   }
  }
 }`+native.slice(end);
 updates.set(placed,native);
 return updates;
}

if(import.meta.main){
 const updates=await multiBodyUpdates(),root=dirname(app);
 const plan=[...updates].map(([file,source])=>({
  file:relative(process.cwd(),file),before:prior.get(file)!,after:hash(source),bytes:Buffer.byteLength(source),
 }));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-multi-item-body",updates,plan,planFile:"ifc-standalone-r397-plan.json"});
}
