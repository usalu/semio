/** 🕳️ Applies exact planar AdvancedBrep admission to independently authored cavity shells. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {innerBoundUpdates,planar} from "./ifc-r393-inner-bound.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),app=resolve(geometry,"../../🧪️prototype/app.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const previous="1870c1521ae0f6e1e8eea88749c431b2d855ce6ae5bf5ac2f345fac42355536d";
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪨 Adds separate bounded shell ownership and verifies closure, orientation and strict nesting. */
export async function voidedBrepUpdates(){
 let source=await Bun.file(planar).text();
 const updates=hash(source)===previous?new Map<string,string>():await innerBoundUpdates();
 source=updates.get(planar)??source;
 assert.equal(hash(source),previous);
 const start=source.indexOf("  const vertices=new Map<bigint,Exact>()");
 const end=source.indexOf("\n };" ,start);
 assert.ok(start>0&&end>start);
 let shell=source.slice(start,end);
 shell=once(shell,'  const solid=node(item,"IFCADVANCEDBREP",1),shell=get(solid.args[0],"IFCCLOSEDSHELL",1);\n',"");
 shell=once(shell,'    if(distance>0n){','    if(inward?distance<0n:distance>0n){');
 shell=once(shell,'  if(coplanar||reentrant||concave||holeCount){','  if(withVoids||coplanar||reentrant||concave||holeCount){');
 shell=once(shell,'   if(volume<=0n)return refuse("outward");\n   await validateClosedShell(positions,triangles,control,reentrant||concave);','   if(inward?volume>=0n:volume<=0n)return refuse(inward?"inward":"outward");\n   if(!withVoids)await validateClosedShell(positions,triangles,control,reentrant||concave);');
 const head=`  const withVoids=entities.get(item)?.name==="IFCADVANCEDBREPWITHVOIDS";
  const solid=node(item,withVoids?"IFCADVANCEDBREPWITHVOIDS":"IFCADVANCEDBREP",withVoids?2:1);
  const outer=get(solid.args[0],"IFCCLOSEDSHELL",1);
  if(!withVoids)return certifyShell(outer,false);
  if(requireSupportingPlanes)return refuse("non-convex-shell");
  const voids=list(solid.args[1],1,7).map(value=>get(value,"IFCCLOSEDSHELL",1));
  const shellIds=[outer.id,...voids.map(shell=>shell.id)];
  if(new Set(shellIds).size!==shellIds.length)return refuse("duplicate-shell");
  const body=await certifyShell(outer,false),faceIds=new Set(body.faces);
  for(const shell of voids){
   const cavity=await certifyShell(shell,true),offset=body.vertices.length;
   if(cavity.faces.some(face=>faceIds.has(face)))return refuse("duplicate-face");
   for(const face of cavity.faces)faceIds.add(face);
   body.faces.push(...cavity.faces);
   body.vertices.push(...cavity.vertices);
   body.triangles.push(...cavity.triangles.map(triangle=>triangle.map(index=>index+offset) as Point));
   body.triangleFaces.push(...cavity.triangleFaces);
   body.edges+=cavity.edges;
   if(body.vertices.length>128||body.edges>256||body.faces.length>128||
      (body.vertices.length+body.triangles.length)*3>(request.maxValues??10_000_000))return refuse("output-budget");
  }
  await validateClosedShell(body.vertices,body.triangles,control,true);
  return {...body,voidShells:shellIds.slice(1)};

  async function certifyShell(shell:IfcEntity,inward:boolean){
`;
 source=source.slice(0,start)+head+shell.split("\n").map(line=>line?" "+line:line).join("\n")+"\n  }"+source.slice(end);
 source=once(source,"Prepares exact planar faces for one closed, possibly reentrant shell.","Prepares exact planar faces for an oriented closed solid with optional enclosed cavities.");
 updates.set(planar,source);
 const update=async(name:string,replacements:[string,string][])=>{
  const file=resolve(geometry,name);
  let value=await Bun.file(file).text();
  for(const [from,to] of replacements)value=once(value,from,to);
  updates.set(file,value);
 };
 await update("certified-placed-preview.ts",[
  ['finding.message==="IFCADVANCEDBREP requires an explicit evaluator"','(finding.message==="IFCADVANCEDBREP requires an explicit evaluator"||finding.message==="IFCADVANCEDBREPWITHVOIDS requires an explicit evaluator")'],
 ]);
 await update("certified-type-solid.ts",[
  ['matching[0]!.entityType!=="IFCADVANCEDBREP"','(matching[0]!.entityType!=="IFCADVANCEDBREP"&&matching[0]!.entityType!=="IFCADVANCEDBREPWITHVOIDS")'],
 ]);
 await update("authored-solid-world.ts",[
  ['  const product = graph.lookup(productId);',`  const solidItem = (value: IfcValue | undefined) => {
    const entity=graph.ref(value);
    return entity.name==="IFCADVANCEDBREPWITHVOIDS"
     ?linked(value,"IFCADVANCEDBREPWITHVOIDS",2):linked(value,"IFCADVANCEDBREP",1);
  };
  const product = graph.lookup(productId);`],
  ['item=linked(items[0],"IFCADVANCEDBREP",1);','item=solidItem(items[0]);'],
  ['item=linked(ifcAggregate(sourceRep.args[3])[0],"IFCADVANCEDBREP",1);','item=solidItem(ifcAggregate(sourceRep.args[3])[0]);'],
  ['  const faces = ifcAggregate(shell.args[0]);',`  const voidShells=item.name==="IFCADVANCEDBREPWITHVOIDS"
   ?ifcAggregate(item.args[1]).map(value=>linked(value,"IFCCLOSEDSHELL",1)):[];
  if(voidShells.length>7)throw Error("ifc.brep.cap-owner");
  const faces=[shell,...voidShells].flatMap(owner=>ifcAggregate(owner.args[0]));`],
  ['localMesh.shell!==shell.id||localMesh.faces.some((face,index)=>face!==identity[index])','localMesh.shell!==shell.id||localMesh.faces.length!==identity.length||localMesh.faces.some((face,index)=>face!==identity[index])'],
 ]);
 await update("certified-solid-appearance.ts",[
  ['shell:bigint};','shell:bigint;voidShells?:readonly bigint[]};'],
  ['graph.directStyle(proof.shell).kind!=="none"||indexed(proof.shell)||indexed(item)','[proof.shell,...proof.voidShells??[]].some(id=>graph.directStyle(id).kind!=="none"||indexed(id))||indexed(item)'],
 ]);
 return updates;
}

if(import.meta.main){
 const updates=await voidedBrepUpdates(),root=dirname(app);
 const plan=await Promise.all([...updates].map(async([file,source])=>({
  file:relative(process.cwd(),file),before:file===planar?previous:hash(await Bun.file(file).text()),
  after:hash(source),bytes:Buffer.byteLength(source),
 })));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-voided-planar-brep",updates,plan,planFile:"ifc-standalone-r394-plan.json"});
}
