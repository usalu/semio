import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
export const files={proof:resolve(root,"🔎️details/✏️edit/private_label.ts"),owner:resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"),source:resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts")};
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("real edit anchor "+a);return s.replace(a,()=>b)};
export function realOwnerUpdates():Map<string,string>{
 let p=readFileSync(files.proof,"utf8"),o=readFileSync(files.owner,"utf8"),e=readFileSync(files.source,"utf8");
 for(const [text,hash] of [[p,"723629f55fe8894ee87bf4806b57239b70c07a16c9a2b10d6d93aca299fc0b28"],[o,"5f00008ecf63791acc4f6881ec98087adb9059f6354047fcccc3fafacec8f800"],[e,"8efa74edae68c4c590be9ecf801a44019f87e1c9e059d46e0139f85653676b5c"]])if(createHash("sha256").update(text).digest("hex")!==hash)throw Error("real edit source preimage");
 p=replace(p,'integer(value: V | undefined): bigint | undefined','real?(value: V | undefined): number | undefined; unset?(value: V | undefined): boolean; integer(value: V | undefined): bigint | undefined');
 p=replace(p,'expected: "IFCLABEL" | "IFCBOOLEAN" | "IFCLOGICAL" | "IFCINTEGER" | "IFCTEXT"','expected: "IFCLABEL" | "IFCBOOLEAN" | "IFCLOGICAL" | "IFCINTEGER" | "IFCTEXT" | "IFCREAL"');
 p=replace(p,'expected:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"','expected:"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"|"IFCREAL"');
 p=replace(p,'expected==="IFCLOGICAL"?"LOGICAL":"INTEGER"','expected==="IFCLOGICAL"?"LOGICAL":expected==="IFCREAL"?"REAL":"INTEGER"');
 p=replace(p,'}else if(expected==="IFCBOOLEAN"||expected==="IFCLOGICAL"){',`}else if(expected==="IFCREAL"){if(graph.standard!=="IFC4"||!graph.values.real||!graph.values.unset?.(property.args[slot(property,"Unit","IFCUNIT")]))throw Error("ifc.scalar.type");const n=graph.values.real(typed.items[0]);if(n===undefined||!Number.isFinite(n))throw Error("ifc.scalar.type");value=Object.is(n,-0)?"-0":String(n);}else if(expected==="IFCBOOLEAN"||expected==="IFCLOGICAL"){`);
 p=replace(p,'expected==="IFCTEXT"?{kind:"text" as const,value:proof.value}:{kind:"integer" as const,value:proof.value}','expected==="IFCTEXT"?{kind:"text" as const,value:proof.value}:expected==="IFCREAL"?{kind:"real" as const,value:proof.value}:{kind:"integer" as const,value:proof.value}');
 p=replace(p,'|{kind:"text";value:string};','|{kind:"text";value:string}|{kind:"real";value:string};');
 p=replace(p,'if(kind!=="integer"||typeof value!=="string"',`if(kind==="real"){if(typeof value!=="string"||value.length<1||value.length>128||!/^[+-]?[0-9]+(?:\\.[0-9]*)?(?:[eE][+-]?[0-9]+)?$/.test(value))throw Error("ifc.scalar.input");const n=Number(value);if(!Number.isFinite(n)||n===0&&/[1-9]/.test(value.split(/[eE]/)[0]!))throw Error("ifc.scalar.range");return{kind,value:Object.is(n,-0)?"-0":String(n)}}if(kind!=="integer"||typeof value!=="string"`);
 o='import {binary64,binary64Value} from "@semio-tech/framework/value/ieee754";\n'+o;
 o=replace(o,'expected.kind==="text"?"IFCTEXT":"IFCINTEGER"','expected.kind==="text"?"IFCTEXT":expected.kind==="real"?"IFCREAL":"IFCINTEGER"');
 o=replace(o,'expected.kind==="text"?item?.kind!=="string"||item.value!==expected.value:item?.kind!=="integer"','expected.kind==="text"?item?.kind!=="string"||item.value!==expected.value:expected.kind==="real"?item?.kind!=="real"||!Object.is(binary64Value(item.value),Number(expected.value)):item?.kind!=="integer"');
 o=replace(o,'next.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:next.value}]}}:{kind:"typedValue",value:{name:"IFCINTEGER"','next.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:next.value}]}}:next.kind==="real"?{kind:"typedValue",value:{name:"IFCREAL",items:[{kind:"real",value:binary64(Number(next.value))}]}}:{kind:"typedValue",value:{name:"IFCINTEGER"');
 o=replace(o,'value.kind==="text"?"IFCTEXT":"IFCINTEGER"','value.kind==="text"?"IFCTEXT":value.kind==="real"?"IFCREAL":"IFCINTEGER"');
 e='import {ifcReal} from "../🚪️io/step-values.ts";\n'+e;
 e=replace(e,'change.value.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:change.value.value}]}}:{kind:"typedValue",value:{name:"IFCINTEGER"','change.value.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:change.value.value}]}}:change.value.kind==="real"?{kind:"typedValue",value:{name:"IFCREAL",items:[ifcReal(Number(change.value.value))]}}:{kind:"typedValue",value:{name:"IFCINTEGER"');
 return new Map([[files.proof,p],[files.owner,o],[files.source,e]]);
}
export function register(){const updates=realOwnerUpdates();plugin({name:"ifc4-real-owner",setup(build){for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
