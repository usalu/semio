import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
export const files={query:resolve(root,"🔎️details/✏️edit/earlier_property_query.ts"),owner:resolve(root,"🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),panel:resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts")};
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("quantity anchor "+a);return s.replace(a,()=>b)};
export function quantityUpdates():Map<string,string>{
 let q=readFileSync(files.query,"utf8"),o=readFileSync(files.owner,"utf8"),p=readFileSync(files.panel,"utf8");
 for(const [text,hash] of [[q,"fe43de6077d222710340cd045aadcfaaad113d144facd25f52eb9077fcc99609"],[o,"607eb5eeea3c920c718aef62da1033d0a6f524fc13a731a453ae90bdc26ea72f"],[p,"7c80c610c572f2f7017654fb9e43793641c1059278afea017fcdf5cde7e368ea"]])if(createHash("sha256").update(text).digest("hex")!==hash)throw Error("quantity preimage changed");
 q=replace(q,'| {kind:"unsupported"}','| {kind:"quantity";type:string;value:string;unit:{kind:"project"}|{kind:"explicit";id:bigint}} | {kind:"unsupported"}');
 q=replace(q,'integer(value:V|undefined):bigint|undefined','decimal?(value:V|undefined):string|undefined;integer(value:V|undefined):bigint|undefined');
 q=replace(q,'   if(rows.length>=limits.rows)throw Error("ifc.properties.limit");',`   const quantityFields:Record<string,string>={IFCQUANTITYLENGTH:"LengthValue",IFCQUANTITYAREA:"AreaValue",IFCQUANTITYVOLUME:"VolumeValue"};
   const quantityField=quantityFields[property.name];
   if(quantity && property.constituentCount===1 && quantityField && graph.values.decimal){
    const number=graph.values.decimal(property.args[slot(property,quantityField)]),rawUnit=property.args[slot(property,"Unit")],unitId=graph.values.reference(rawUnit);
    const unit=graph.values.unset(rawUnit)?{kind:"project" as const}:unitId!==undefined && unitId>0n && unitId<=maxId?{kind:"explicit" as const,id:unitId}:undefined;
    if(number!==undefined && unit)value={kind:"quantity",type:property.name,value:number,unit};
   }
   if(rows.length>=limits.rows)throw Error("ifc.properties.limit");`);
 q=replace(q,'(value.kind==="label"||value.kind==="scalar"?value.value.length:0)+(value.kind==="scalar"?value.type.length:0)','(value.kind==="label"||value.kind==="scalar"||value.kind==="quantity"?value.value.length:0)+(value.kind==="scalar"||value.kind==="quantity"?value.type.length:0)');
 const old='this.#check(revision);const captured=this.#snapshot,graph=Object.assign(new Ifc2x3GeometryGraph(captured.document),{header:()=>captured.document.header});\n const result=await queryEarlierProperties';
 const replacement=`this.#check(revision);const captured=this.#snapshot,base=new Ifc2x3GeometryGraph(captured.document),graph=Object.assign(base,{header:()=>captured.document.header,values:{...base.values,decimal:(value:Part21Value|undefined):string|undefined=>{
  if(value?.kind!=="real")return;const d=value.value,scale=d.scale,exponent=d.exponent??0;
  if(typeof d.coefficient!=="string"||!/^\\d+$/.test(d.coefficient)||d.coefficient.length>4096||!Number.isSafeInteger(scale)||!Number.isSafeInteger(exponent)||!Number.isSafeInteger(exponent-scale))return;
  return (d.negative?"-":"")+d.coefficient+"e"+(exponent-scale);
 }}});
 const result=await queryEarlierProperties`;
 o=replace(o,old,replacement);
 p=replace(p,'| {kind: "unsupported"}','| {kind: "quantity"; type: string; value: string; unit: {kind:"project"} | {kind:"explicit"; id:bigint}} | {kind: "unsupported"}');
 p=replace(p,'readOnly:"Read-only",','readOnly:"Read-only", parsedDecimal:"Parsed decimal", projectUnit:"Project unit unresolved", explicitUnit:"Explicit unit reference",');
 p=replace(p,'readOnly:"Schreibgeschützt",','readOnly:"Schreibgeschützt", parsedDecimal:"Gelesener Dezimalwert", projectUnit:"Projekteinheit ungeklärt", explicitUnit:"Expliziter Einheitenverweis",');
 p=replace(p,'row?.value.kind === "label" || row?.value.kind === "scalar" ? row.value.value : ""','row?.value.kind === "label" || row?.value.kind === "scalar" || row?.value.kind === "quantity" ? row.value.value : ""');
 p=replace(p,'  else if (row.value.kind !== "unset" && row.value.kind !== "unsupported") return;',`  else if (row.value.kind === "quantity") { if (typeof row.value.type !== "string" || typeof row.value.value !== "string" || row.editable || !row.value.unit || (row.value.unit.kind !== "project" && !(row.value.unit.kind === "explicit" && idValid(row.value.unit.id)))) return; }
  else if (row.value.kind !== "unset" && row.value.kind !== "unsupported") return;`);
 p=replace(p,'row?.value.kind==="scalar"?row.value.type:"";','row?.value.kind==="scalar"?row.value.type:row?.value.kind==="quantity"&&text?row.value.type+" · "+text.parsedDecimal+" · "+(row.value.unit.kind==="project"?text.projectUnit:text.explicitUnit+" #"+row.value.unit.id):"";');
 return new Map([[files.query,q],[files.owner,o],[files.panel,p]]);
}
export function register(){const updates=quantityUpdates();plugin({name:"earlier-quantity",setup(build){for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
export function pins(){return Object.fromEntries([...quantityUpdates()].map(([path,value])=>[path,{before:createHash("sha256").update(readFileSync(path)).digest("hex"),after:createHash("sha256").update(value).digest("hex")}]));}
