/** 🖼️ Reads one authored planar face for a separate, bounded illustration. */
import type {IfcSnapshot,IfcEntity,IfcValue} from "../🧬️schema/📸️snapshot/🟦️.ts";
import {ifcIsSubtype} from "../🧬️schema/📚️catalog/🟦️.ts";
import {readIfcAxisAlignedAdvancedCap} from "./ifc-axis-aligned-advanced-cap.ts";

function ref(value:IfcValue|undefined):bigint{if(value?.kind!=="reference")throw Error("cap.reference");return value.value;}
function refs(value:IfcValue|undefined,max:number):bigint[]{
 if(value?.kind!=="aggregate"||value.value.length<1||value.value.length>max)throw Error("cap.limit");
 return value.value.map(ref);
}

/** 🧭 Qualifies a selected product's direct AdvancedBrep and its explicit straight planar face. */
export async function inspectCapPanel(snapshot:IfcSnapshot,original:Blob,productId:bigint,signal:AbortSignal){
 if(original.size>10000000||snapshot.entities.length>20000)throw Error("cap.limit");
 const map=new Map<bigint,IfcEntity>();
 for(let i=0;i<snapshot.entities.length;i++){
  if(i%128===0){signal.throwIfAborted();await new Promise<void>(resolve=>setTimeout(resolve,0));}
  const row=snapshot.entities[i]!;
  if(map.has(row.id))throw Error("cap.source");
  map.set(row.id,row);
 }
 signal.throwIfAborted();
 const get=(id:bigint)=>{const value=map.get(id);return value?.id===id&&!value.complex?.length?value:undefined;};
 const item=(id:bigint,name:string,n:number)=>{const value=get(id);if(!value||value.name!==name||value.args.length!==n)throw Error("cap.source");return value;};
 const product=get(productId);
 if(!product||!ifcIsSubtype(product.name,"IFCPRODUCT")||product.args.length<7)throw Error("cap.product");
 const shape=item(ref(product.args[6]),"IFCPRODUCTDEFINITIONSHAPE",3);
 const representations=refs(shape.args[2],16);
 const faces:{faceId:bigint;surfaceId:bigint;positions:[number,number,number][];axis:number}[]=[];
 let work=0;
 for(const id of representations){
  signal.throwIfAborted();await new Promise<void>(resolve=>setTimeout(resolve,0));
  const representation=item(id,"IFCSHAPEREPRESENTATION",4);
  if(representation.args[2]?.kind!=="string"||representation.args[2].value!=="AdvancedBrep")continue;
  for(const itemId of refs(representation.args[3],16)){
   const solid=item(itemId,"IFCADVANCEDBREP",1),shell=item(ref(solid.args[0]),"IFCCLOSEDSHELL",1);
   for(const faceId of refs(shell.args[0],64)){
    if(++work>128)throw Error("cap.limit");
    signal.throwIfAborted();await new Promise<void>(resolve=>setTimeout(resolve,0));
    try{
     const cap=readIfcAxisAlignedAdvancedCap(get,faceId);
     const axis=[0,1,2].filter(d=>cap.positions.every(p=>p[d]===cap.positions[0]![d]));
     if(axis.length!==1||cap.positions.some(p=>p.some(n=>!Number.isFinite(n))))continue;
     faces.push({faceId,surfaceId:cap.surfaceId,positions:cap.positions,axis:axis[0]!});
    }catch{}
   }
  }
 }
 signal.throwIfAborted();
 if(faces.length!==1)throw Error("cap.ambiguous");
 return faces[0]!;
}
