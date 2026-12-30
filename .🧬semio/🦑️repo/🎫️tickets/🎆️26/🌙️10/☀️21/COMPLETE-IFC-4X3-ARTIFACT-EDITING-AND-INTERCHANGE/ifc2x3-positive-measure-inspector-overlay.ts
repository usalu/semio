import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),proto=resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const files={query:resolve(root,"🔎️details/✏️edit/earlier_property_query.ts"),owner:resolve(root,"🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),panel:resolve(proto,"earlier-property-panel.ts")};
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("measure inspection anchor "+a);return s.replace(a,()=>b)};
export function measureInspectionUpdates():Map<string,string>{
 let q=readFileSync(files.query,"utf8"),o=readFileSync(files.owner,"utf8"),p=readFileSync(files.panel,"utf8");
 for(const [text,hash] of [[q,"844cdb3ec84a3125de387aca024a386804e57ff6dab34723d4ed943916c67aa8"],[o,"f429d8b4068a9ef69f2ea07e830e345359efab7a5ef71ec18a11ce33ce33a92b"],[p,"da63e806fc12705bb6f078f27a5f78318fc6eb57a429985523869980ef006ee0"]])if(createHash("sha256").update(text).digest("hex")!==hash)throw Error("measure inspection preimage");
 q=replace(q,'{kind:"quantity";type:string;value:string;unit:', '{kind:"quantity"|"measure";type:string;value:string;unit:');
 q=replace(q,' subtype(actual:string,expected:string):boolean;',' subtype(actual:string,expected:string):boolean;\n enumMembers?(name:string):readonly string[]|undefined;');
 const anchor='     else if(kind==="IFCINTEGER") {const integer=graph.values.integer(data);if(integer!==undefined)value={kind:"scalar",type:kind,value:integer.toString()};}';
 q=replace(q,anchor,anchor+`\n     else if(kind==="IFCPOSITIVELENGTHMEASURE"&&set.constituentCount===1&&property.constituentCount===1&&graph.standard==="IFC2X3"&&graph.values.decimal){const decimal=graph.values.decimal(data),rawUnit=property.args[slot(property,"Unit")],unitId=graph.values.reference(rawUnit),unit=graph.values.unset(rawUnit)?{kind:"project" as const}:unitId!==undefined&&unitId>0n&&unitId<=maxId?{kind:"explicit" as const,id:unitId}:undefined;if(decimal&&/^[0-9]+e-?[0-9]+$/.test(decimal)&&!/^0+e/.test(decimal)&&unit)value={kind:"measure",type:kind,value:decimal,unit};}`);
 q=replace(q,'(value.kind==="label"||value.kind==="scalar"||value.kind==="quantity"?value.value.length:0)+(value.kind==="scalar"||value.kind==="quantity"?value.type.length:0)','(value.kind==="label"||value.kind==="scalar"||value.kind==="quantity"||value.kind==="measure"?value.value.length:0)+(value.kind==="scalar"||value.kind==="quantity"||value.kind==="measure"?value.type.length:0)');
 q=replace(q,'rows.some(row=>row.value.kind==="quantity")','rows.some(row=>row.value.kind==="quantity"||row.value.kind==="measure")');
 q=replace(q,'const spec=specs[row.value.type as keyof typeof specs];','const spec=specs[(row.value.kind==="measure"?"IFCQUANTITYLENGTH":row.value.type) as keyof typeof specs];');
 q=replace(q,'if(row.value.kind!=="quantity")continue;','if(row.value.kind!=="quantity"&&row.value.kind!=="measure")continue;');
 const old='if(unit===undefined||seen.has(unit)||!entity||entity.name!=="IFCSIUNIT"||entity.constituentCount!==1||!graph.values.enumeration(unitField(entity,"UnitType","IFCUNITENUM"))){ok=false;break;}seen.add(unit);candidates.push(unit);';
 const updated=`if(unit===undefined||seen.has(unit)||!entity||entity.constituentCount!==1){ok=false;break;}
      const valid=(name:string,value:V|undefined)=>{const entry=graph.values.enumeration(value);return entry!==undefined&&!!catalog.enumMembers?.(name)?.includes(entry)};
      if(catalog.subtype(entity.name,"IFCNAMEDUNIT")){const value=unitField(entity,"UnitType","IFCUNITENUM");if(entity.name==="IFCSIUNIT"&&!catalog.enumMembers){if(!graph.values.enumeration(value)){ok=false;break}}else if(!valid("IFCUNITENUM",value)){ok=false;break}}
      else if(entity.name==="IFCDERIVEDUNIT"){if(!valid("IFCDERIVEDUNITENUM",unitField(entity,"UnitType","IFCDERIVEDUNITENUM"))){ok=false;break}}
      else if(entity.name==="IFCMONETARYUNIT"){if(!valid("IFCCURRENCYENUM",unitField(entity,"Currency","IFCCURRENCYENUM"))){ok=false;break}}
      else {ok=false;break}seen.add(unit);candidates.push(unit);`;
 q=replace(q,old,updated);
 o=replace(o,'ifc2x3AttributeDeclarations,ifc2x3IsSubtype,ifc2x3SelectAccepts','ifc2x3AttributeDeclarations,ifc2x3EnumMembers,ifc2x3IsSubtype,ifc2x3SelectAccepts');
 o=replace(o,'queryEarlierProperties(graph,{attributes:ifc2x3AttributeDeclarations,subtype:ifc2x3IsSubtype}','queryEarlierProperties(graph,{attributes:ifc2x3AttributeDeclarations,subtype:ifc2x3IsSubtype,enumMembers:ifc2x3EnumMembers}');
 p=replace(p,'{kind: "quantity"; type: string; value: string; unit:', '{kind: "quantity" | "measure"; type: string; value: string; unit:');
 p=replace(p,'row?.value.kind === "quantity" ? displayQuantityDecimal','row?.value.kind === "quantity" || row?.value.kind === "measure" ? displayQuantityDecimal');
 p=replace(p,'row.value.kind === "quantity") { if','(row.value.kind === "quantity" || row.value.kind === "measure")) { if');
 p=replace(p,'row?.value.kind==="quantity"&&text?', '(row?.value.kind==="quantity"||row?.value.kind==="measure")&&text?');
 return new Map([[files.query,q],[files.owner,o],[files.panel,p]]);
}
export function register(){const updates=measureInspectionUpdates();plugin({name:"ifc2x3-measure-inspection",setup(build){for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
