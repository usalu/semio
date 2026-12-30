/** 🎯 Triangulates a fully explicit planar AdvancedFace cap in its declared axis-aligned plane. */
import {ifcNumber} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type {IfcEntity,IfcValue} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import {triangulateRings,type RingPoint} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🕳️rings/🟦️.ts";
import {readIfcStraightAdvancedBoundary} from "./ifc-straight-advanced-boundary.ts";

type Lookup=(id:bigint)=>IfcEntity|undefined;

function linked(lookup:Lookup,reference:IfcValue|undefined,name:string,count:number):IfcEntity {
  if(reference?.kind!=="reference")throw Error("ifc.brep.cap-plane");
  const owner=lookup(reference.value);
  if(owner?.id!==reference.value||owner.name!==name||owner.args.length!==count)throw Error("ifc.brep.cap-plane");
  return owner;
}

function triple(owner:IfcEntity):RingPoint {
  const values=owner.args[0];
  if(values?.kind!=="aggregate"||values.value.length!==3)throw Error("ifc.brep.cap-plane");
  const [x,y,z]=values.value;
  return [ifcNumber(x),ifcNumber(y),ifcNumber(z)];
}

function signedArea2(a:RingPoint,b:RingPoint,c:RingPoint,axis:number):number {
  const x=(axis+1)%3,y=(axis+2)%3;
  return (b[x]!-a[x]!)*(c[y]!-a[y]!)-(b[y]!-a[y]!)*(c[x]!-a[x]!);
}

/** 🪜 Reads and validates the cap without making an admission decision for the containing shell. */
export function readIfcAxisAlignedAdvancedCap(lookup:Lookup,faceId:bigint) {
  const boundary=readIfcStraightAdvancedBoundary(lookup,faceId);
  const surface=lookup(boundary.surfaceId);
  if(surface?.name!=="IFCPLANE"||surface.args.length!==1)throw Error("ifc.brep.cap-plane");
  const placement=linked(lookup,surface.args[0],"IFCAXIS2PLACEMENT3D",3);
  const frameOrigin=triple(linked(lookup,placement.args[0],"IFCCARTESIANPOINT",1));
  const axis=triple(linked(lookup,placement.args[1],"IFCDIRECTION",1));
  if(axis.filter(value=>value!==0).length!==1)throw Error("ifc.brep.cap-plane");
  const direction=axis.findIndex(value=>value!==0);
  if(placement.args[2]?.kind!=="unset"){
    const reference=triple(linked(lookup,placement.args[2],"IFCDIRECTION",1));
    if(!reference.some((value,index)=>index!==direction&&value!==0))throw Error("ifc.brep.cap-plane");
  }
  const positions=boundary.edges.map(({start}):RingPoint=>[...start]);
  if(positions.some(point=>point[direction]!==frameOrigin[direction]))throw Error("ifc.brep.cap-plane");
  const expectedSign=Math.sign(axis[direction]!)*(boundary.sameSense?1:-1);
  const triangles=triangulateRings(positions,[[0,1,2,3]],()=>{});
  if(triangles.length!==2)throw Error("ifc.brep.cap-orientation");
  for(const [a,b,c] of triangles){
    const area=signedArea2(positions[a]!,positions[b]!,positions[c]!,direction);
    if(!Number.isFinite(area)||!(area*expectedSign>0))throw Error("ifc.brep.cap-orientation");
  }
  return {surfaceId:boundary.surfaceId,positions,triangles};
}
