import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/",core=resolve(root,"🔎️details/✏️edit/private_label.ts");
const original=readFileSync(core,"utf8"),hash=(s:string)=>createHash("sha256").update(s).digest("hex");
if(hash(original)!=="7ca2e1f3b01f5709eab438fdcebb1cbd2db3bb28dcfcb1541a2d6753fe436fcd")throw Error("R159 core changed");
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("scalar core anchor: "+a.slice(0,100));return s.replace(a,b);};
let source=replace(original,'typed(value: V | undefined): { name: string; items: readonly V[] } | undefined','typed(value: V | undefined): { name: string; items: readonly V[] } | undefined; enumeration(value: V | undefined): string | undefined; integer(value: V | undefined): bigint | undefined');
const header=source.split("\n").find(line=>line.startsWith("export async function provePrivateLabel<"));if(!header)throw Error("proof header");
const inner=header.replace("export async function provePrivateLabel", "async function provePrivateValue").replace('progress: (work: number, limit: number) => void = () => {}):','progress: (work: number, limit: number) => void, expected: "IFCLABEL" | "IFCBOOLEAN" | "IFCINTEGER"):');if(inner===header)throw Error("proof header transform");source=replace(source,header,inner);
const tail=` if (!typed || typed.name.toUpperCase() !== "IFCLABEL" || typed.items.length !== 1) throw Error("ifc.label.type");
 const domain = catalog.resolveType({ kind: "named", name: "IFCLABEL", width: null, fixed: false });
 if (!catalog.selectAccepts("IFCVALUE", "IFCLABEL") || domain?.kind !== "named" || domain.name !== "STRING" || domain.width !== (graph.standard === "IFC4" ? 255 : null)) throw Error("ifc.label.domain");
 const value = graph.values.text(typed.items[0]); if (value === undefined) throw Error("ifc.label.type");
 validateLabelPayload({ value }, graph.standard); check(); return { value, slot: nominal, index: ids.get(request.property)! };
}`;
const replacement=` if(!typed || typed.name.toUpperCase()!==expected || typed.items.length!==1)throw Error("ifc.label.type");
 const domain=catalog.resolveType({kind:"named",name:expected,width:null,fixed:false});const primitive=expected==="IFCLABEL"?"STRING":expected==="IFCBOOLEAN"?"BOOLEAN":"INTEGER";
 if(!catalog.selectAccepts("IFCVALUE",expected)||domain?.kind!=="named"||domain.name!==primitive||domain.width!==(expected==="IFCLABEL"?(graph.standard==="IFC4"?255:null):null))throw Error("ifc.label.domain");
 let value:string;if(expected==="IFCLABEL"){const text=graph.values.text(typed.items[0]);if(text===undefined)throw Error("ifc.label.type");validateLabelPayload({value:text},graph.standard);value=text;}else if(expected==="IFCBOOLEAN"){const e=graph.values.enumeration(typed.items[0]);if(e!=="T"&&e!=="F")throw Error("ifc.scalar.type");value=e;}else{const n=graph.values.integer(typed.items[0]);if(n===undefined||n < -9223372036854775808n||n>9223372036854775807n)throw Error("ifc.scalar.type");value=n.toString();}
 check();return {value,slot:nominal,index:ids.get(request.property)!};
}
export async function provePrivateLabel<V>(graph:LabelGraph<V>,catalog:LabelCatalog,request:LabelRequest,revision:()=>string,signal:AbortSignal,yieldControl:()=>Promise<void>,progress:(work:number,limit:number)=>void=()=>{}){return await provePrivateValue(graph,catalog,request,revision,signal,yieldControl,progress,"IFCLABEL");}
export async function provePrivateScalar<V>(graph:LabelGraph<V>,catalog:LabelCatalog,request:LabelRequest,revision:()=>string,signal:AbortSignal,yieldControl:()=>Promise<void>,expected:"IFCBOOLEAN"|"IFCINTEGER",progress:(work:number,limit:number)=>void=()=>{}){const proof=await provePrivateValue(graph,catalog,request,revision,signal,yieldControl,progress,expected);return {...proof,value:expected==="IFCBOOLEAN"?{kind:"boolean" as const,value:proof.value==="T"}:{kind:"integer" as const,value:proof.value}};}
export type PrivateScalarValue={kind:"boolean";value:boolean}|{kind:"integer";value:string};
export function validatePrivateScalar(input:unknown):PrivateScalarValue{if(!input||typeof input!=="object"||Object.getPrototypeOf(input)!==Object.prototype)throw Error("ifc.scalar.input");const keys=Reflect.ownKeys(input),fields=Object.getOwnPropertyDescriptors(input);if(keys.length!==2||!keys.includes("kind")||!keys.includes("value")||!["kind","value"].every(key=>fields[key]?.enumerable&&"value" in fields[key]!))throw Error("ifc.scalar.input");const kind=fields.kind!.value,value=fields.value!.value;if(kind==="boolean"&&typeof value==="boolean")return{kind,value};if(kind!=="integer"||typeof value!=="string"||value.length>20||!/^(?:0|-[1-9][0-9]*|[1-9][0-9]*)$/u.test(value))throw Error("ifc.scalar.input");const integer=BigInt(value);if(integer< -9223372036854775808n||integer>9223372036854775807n)throw Error("ifc.scalar.range");return{kind,value};}
`;
source=replace(source,tail,replacement);
export const updates=new Map([[core,source]]);export const digest=hash(source);
export function register(){plugin({name:"private-scalar-core",setup(builder){builder.onLoad({filter:/private_label\.ts$/u},args=>args.path===core?{contents:source,loader:"ts",resolveDir:dirname(core)}:undefined);}});}
