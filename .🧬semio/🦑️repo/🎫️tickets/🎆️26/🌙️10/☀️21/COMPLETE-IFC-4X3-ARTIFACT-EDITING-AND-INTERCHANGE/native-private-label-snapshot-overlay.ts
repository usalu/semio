/** 🧩 In-memory owner method using the fixed ticket scanner; no live source is changed. */
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const ownerPath=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts");
const donor=resolve(import.meta.dirname,"native-private-label-source-scan.ts");
const anchor=" async checkPrivateLabel(revision:string,request:";
const method=`
 async snapshotPrivateLabelV1(revision:string,request:{product:bigint;set:bigint;relation:bigint;property:bigint},control:PrivateLabelControl){
  this.#check(revision);control.signal.throwIfAborted();
  const address={product:request.product,set:request.set,relation:request.relation,property:request.property},captured=this.#snapshot,source=this.#source;
  if(source===undefined)throw Error("ifc.label.source");
  const check=()=>{control.signal.throwIfAborted();this.#check(revision);if(this.#snapshot!==captured||this.#source!==source)throw Error("ifc.label.stale")};
  const graph=Object.assign(new Ifc2x3GeometryGraph(captured.document),{header:()=>captured.document.header});
  const proof=await provePrivateLabel(graph,{attributes:ifc2x3AttributeDeclarations,subtype:ifc2x3IsSubtype,selectAccepts:ifc2x3SelectAccepts,resolveType:ifc2x3ResolveType},{...address,revision},()=>this.revision,control.signal,control.yieldControl,(work,limit)=>control.progress("edition-label-proof",work,limit));check();
  const item=captured.document.instances[proof.index],entity=item?.entities[0],unit=entity?.arguments[3];
  if(item?.id!==address.property||item.entities.length!==1||entity?.typeName!=="IFCPROPERTYSINGLEVALUE"||entity.arguments.length!==4||proof.slot!==2||unit?.kind!=="unset")throw Error("ifc.label.unit");
  const raw=await snapshotPrivateLabelSourceV1(source,address.property,proof.value,control,check);check();
  return {revision,...address,raw,type:"IFCLABEL" as const,unit:"absent" as const,value:proof.value};
 }
`;
/** 🧷 Apply exactly once to the source owned by the IFC2X3 worker. */
export function privateLabelSnapshotOverlayV1(source:string):string {
 if(createHash("sha256").update(source).digest("hex")!=="7ea9dd9eec6aa56c45e30bf4b4ac78a0672f923a18881b83818fd0518092693e"||source.split(anchor).length!==2||source.includes("snapshotPrivateLabelV1("))throw Error("ifc.label.overlay");
 return `import {snapshotPrivateLabelSourceV1} from ${JSON.stringify(donor)};\n`+source.replace(anchor,method+anchor);
}
export function registerPrivateLabelSnapshotV1(){
 const source=privateLabelSnapshotOverlayV1(readFileSync(ownerPath,"utf8"));
 plugin({name:"private-label-snapshot-v1",setup(build){build.onLoad({filter:new RegExp("^"+ownerPath.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$")},()=>({contents:source,loader:"ts",resolveDir:dirname(ownerPath)}))}});
}
