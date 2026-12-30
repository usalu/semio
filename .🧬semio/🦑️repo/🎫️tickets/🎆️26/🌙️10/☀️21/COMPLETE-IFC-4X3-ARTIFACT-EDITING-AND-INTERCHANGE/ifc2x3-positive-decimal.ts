import {resolve} from "node:path";
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),{ifcReal}=await import(base+"/🚪️io/step-values.ts"),{inspectIfc4x3Source,certifyIfcSourceUtf8,spliceIfc4x3SourceBlob}=await import(base+"/🧪️prototype/source-edits.ts");
type Decimal=Readonly<{token:string;coefficient:string;exponent:number}>;
const admitted=new WeakSet<Decimal>();
/** 🔢 Admit a bounded, strictly positive IFC2x3 decimal without binary64 rounding. */
export function parsePositiveDecimal(input:string):Decimal{
 if(typeof input!=="string"||input.length<1||input.length>128)throw Error("ifc.decimal.input");
 const match=/^\+?([0-9]+)(?:\.([0-9]*))?(?:[eE]([+-]?[0-9]+))?$/.exec(input);if(!match)throw Error("ifc.decimal.input");
 const power=match[3]===undefined?0:Number(match[3]);if(!Number.isSafeInteger(power)||Math.abs(power)>4096)throw Error("ifc.decimal.range");
 let coefficient=(match[1]!+(match[2]??"")).replace(/^0+/,"");if(!coefficient)throw Error("ifc.decimal.positive");
 let exponent=power-(match[2]?.length??0);while(coefficient.endsWith("0")){coefficient=coefficient.slice(0,-1);exponent++}
 if(!Number.isSafeInteger(exponent)||Math.abs(exponent)>4096)throw Error("ifc.decimal.range");
 const value=Object.freeze({token:coefficient+".E"+exponent,coefficient,exponent});admitted.add(value);return value;
}
/** 🪶 Test-only lexical custody; caller must separately prove occurrence ownership and unit context. */
export async function splicePositiveDecimal(original:Blob,source:string,id:bigint,before:Decimal,after:Decimal,signal?:AbortSignal):Promise<Blob>{
 if(!admitted.has(before)||!admitted.has(after)||typeof id!=="bigint"||id<=0n)throw Error("ifc.decimal.admission");
 if(!await certifyIfcSourceUtf8(original,source,{signal}))throw Error("ifc.decimal.source");
 const numeric=Number(before.token),sentinel=Object.is(numeric,1)?2:1,typed={kind:"typedValue" as const,value:{name:"IFCPOSITIVELENGTHMEASURE",items:[ifcReal(sentinel)]}};
 const spans=await inspectIfc4x3Source(source,{entities:new Map([[id,new Map([[2,typed]])]]),typedPropertySlots:new Map([[id,new Set([2])]])},{signal});if(!spans||spans.length!==1)throw Error("ifc.decimal.slot");
 const span=spans[0]!,raw=source.slice(span.start,span.end),match=/^IFCPOSITIVELENGTHMEASURE\s*\(\s*([+0-9.eE-]+)\s*\)$/i.exec(raw);if(!match||parsePositiveDecimal(match[1]!).token!==before.token)throw Error("ifc.decimal.preimage");
 if(before.token===after.token)return original;
 const output=await spliceIfc4x3SourceBlob(original,source,[{start:span.start,end:span.end,text:"IFCPOSITIVELENGTHMEASURE("+after.token+")"}],{signal});if(!output)throw Error("ifc.decimal.source");return output;
}
