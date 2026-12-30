import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
export const files={query:resolve(root,"🔎️details/✏️edit/earlier_property_query.ts"),panel:resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts")};
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("binary64 anchor "+a);return s.replace(a,()=>b)};
export function realUpdates():Map<string,string>{
 let q=readFileSync(files.query,"utf8"),p=readFileSync(files.panel,"utf8");
 for(const [text,hash] of [[q,"6ac359adfa5bebb89838ddf392f279afee3d7e3f6670436850debbf99f310b35"],[p,"97e75d52e7fe89a0150409a6b80580ba80ba3151db787c06edd669cc7318f4c0"]])if(createHash("sha256").update(text).digest("hex")!==hash)throw Error("real source preimage changed");
 q=replace(q,'decimal?(value:V|undefined):string|undefined;integer(value:V|undefined):bigint|undefined','decimal?(value:V|undefined):string|undefined;real?(value:V|undefined):number|undefined;integer(value:V|undefined):bigint|undefined');
 const anchor='     else if(kind==="IFCINTEGER") {const integer=graph.values.integer(data);if(integer!==undefined)value={kind:"scalar",type:kind,value:integer.toString()};}';
 q=replace(q,anchor,anchor+'\n     else if(kind==="IFCREAL"&&property.constituentCount===1&&graph.standard==="IFC4"&&graph.values.real&&graph.values.unset(property.args[slot(property,"Unit")])){const number=graph.values.real(data);if(number!==undefined&&Number.isFinite(number))value={kind:"scalar",type:kind,value:Object.is(number,-0)?"-0":number.toString()};}');
 p=replace(p,'readOnly:"Read-only",','readOnly:"Read-only", binary64:"Binary64 approximation",');
 p=replace(p,'readOnly:"Schreibgeschützt",','readOnly:"Schreibgeschützt", binary64:"Binär64-Näherungswert",');
 p=replace(p,'row?.value.kind==="scalar"?row.value.type:row?.value.kind==="quantity"','row?.value.kind==="scalar"?row.value.type+(row.value.type==="IFCREAL"&&text?" · "+text.binary64:""):row?.value.kind==="quantity"');
 return new Map([[files.query,q],[files.panel,p]]);
}
export function register(){const updates=realUpdates();plugin({name:"ifc4-real-inspection",setup(build){for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
export function pins(){return Object.fromEntries([...realUpdates()].map(([path,value])=>[path,{before:createHash("sha256").update(readFileSync(path)).digest("hex"),after:createHash("sha256").update(value).digest("hex")}]));}
