/** 🧬 Ticket-only exact ownership comparison, free of tool runtime dependencies. */
type Address=Readonly<{product:bigint;relation:bigint;set:bigint;property:bigint}>;
type Control=Readonly<{signal:AbortSignal;yieldControl:()=>Promise<void>;progress:(phase:string,completed:number,total:number)=>void}>;
type Entity=Readonly<{id:bigint;entities:readonly {typeName:string;arguments:readonly unknown[]}[]}>;
type Snapshot=Readonly<{document:{instances:readonly Entity[]}}>;
type Proof=Address & Readonly<{owner:string;revision:string;raw:string;type:"IFCLABEL";unit:"absent";ownership:string;value:string}>;

/** 📋 Captures the exact decoded relationship, set and property records under the held owner fence. */
export async function snapshotLabelOwnershipV1(snapshot:Snapshot,address:Address,control:Control,check:()=>void):Promise<string>{
 const found=new Map<bigint,Entity>(),wanted=new Set(Object.values(address)),instances=snapshot.document.instances;
 if(instances.length>131072)throw Error("ifc.label.capacity");
 for(let i=0;i<instances.length;i++){
  const row=instances[i]!;
  if(wanted.has(row.id)){if(found.has(row.id)||row.entities.length!==1)throw Error("ifc.label.identity");found.set(row.id,row)}
  if((i+1)%256===0){check();control.progress("label-owner-records",i+1,instances.length);await control.yieldControl();check()}
 }
 check();
 const product=found.get(address.product),relation=found.get(address.relation),set=found.get(address.set),property=found.get(address.property);
 if(!product||!relation||!set||!property||relation.entities[0]!.typeName!=="IFCRELDEFINESBYPROPERTIES"||set.entities[0]!.typeName!=="IFCPROPERTYSET"||property.entities[0]!.typeName!=="IFCPROPERTYSINGLEVALUE")throw Error("ifc.label.owner");
 let work=0,budget=0;
 const encodeAll=async(values:readonly unknown[],depth:number)=>{const result:unknown[]=[];for(const value of values)result.push(await encode(value,depth));return result};
 const encode=async(value:any,depth:number):Promise<unknown>=>{
  if(depth>32||++work>4096)throw Error("ifc.label.evidence-limit");
  if(work%256===0){check();control.progress("label-owner-evidence",work,4096);await control.yieldControl();check()}
  if(!value||typeof value!=="object")throw Error("ifc.label.evidence");
  if(value.kind==="unset")return ["unset"];
  if(value.kind==="ref"&&typeof value.value==="bigint"&&value.value>0n)return ["ref",value.value.toString()];
  if(value.kind==="str"&&typeof value.value==="string"&&value.value.length<=8192){budget+=value.value.length*6;if(budget>65536)throw Error("ifc.label.evidence-limit");return ["str",value.value]}
  if(value.kind==="list"&&Array.isArray(value.values))return ["list",await encodeAll(value.values,depth+1)];
  if(value.kind==="typed"&&typeof value.typeName==="string"&&value.typeName.length<=128&&Array.isArray(value.values))return ["typed",value.typeName,await encodeAll(value.values,depth+1)];
  throw Error("ifc.label.evidence");
 };
 const record=async(row:Entity)=>[row.id.toString(),row.entities[0]!.typeName,await encodeAll(row.entities[0]!.arguments,0)];
 const evidence=JSON.stringify({product:[product.id.toString(),product.entities[0]!.typeName],relation:await record(relation),set:await record(set),property:await record(property)});
 check();if(evidence.length>65536||new TextEncoder().encode(evidence).length>65536)throw Error("ifc.label.evidence-limit");
 return evidence;
}
const fields=["owner","product","relation","set","property","raw","type","unit","ownership","value"] as const;
const all=[...fields,"revision"].sort().join();
const uuid=/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/u;
function valid(value:unknown):value is Proof {
 if(!value||typeof value!=="object"||Array.isArray(value)||Object.getPrototypeOf(value)!==Object.prototype||Object.keys(value).sort().join()!==all)return false;
 const v=value as Proof;
 if(typeof v.owner!=="string"||!uuid.test(v.owner)||typeof v.revision!=="string"||!v.revision.startsWith(v.owner+":")||!/^(0|[1-9][0-9]{0,39})$/u.test(v.revision.slice(v.owner.length+1)))return false;
 if(![v.product,v.relation,v.set,v.property].every(id=>typeof id==="bigint"&&id>0n&&id<=18446744073709551615n))return false;
 if(v.type!=="IFCLABEL"||v.unit!=="absent"||typeof v.value!=="string"||v.value.length>32767||typeof v.raw!=="string"||!v.raw||v.raw.length>8192||typeof v.ownership!=="string"||!v.ownership||v.ownership.length>65536)return false;
 const encoder=new TextEncoder();return encoder.encode(v.raw).length<=8192&&encoder.encode(v.ownership).length<=65536;
}
/** ⚖️ Compare only owner-issued proofs; a changed revision is allowed. */
export function samePrivateLabelV1(a:Proof,b:Proof):boolean {
 return valid(a)&&valid(b)&&fields.every(key=>a[key]===b[key]);
}

