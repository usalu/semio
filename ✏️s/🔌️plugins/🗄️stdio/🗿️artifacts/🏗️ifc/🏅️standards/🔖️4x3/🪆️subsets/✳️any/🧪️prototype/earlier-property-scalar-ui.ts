import {validatePrivateScalar} from "../../../../../🔎️details/✏️edit/private_label.ts";
export type EarlierScalarValue={kind:"logical";value:"T"|"F"|"U"}|{kind:"boolean";value:boolean}|{kind:"integer";value:string}|{kind:"text";value:string}|{kind:"real";value:string}|{kind:"positive-length";value:string}|{kind:"quantity-length"|"quantity-area"|"quantity-volume";value:string}|{kind:"count";value:string}|{kind:"normalised-ratio";value:string}|{kind:"length";value:string}|{kind:"area";value:string}|{kind:"volume";value:string}|{kind:"angle";value:string}|{kind:"temperature";value:string}|{kind:"mass";value:string}|{kind:"identifier";value:string};
/** 🔢 Parse an editable scalar using the existing STEP signed-64-bit boundary. */
export function parseScalarDraft(type:string,input:string,language?:"en"|"de"):EarlierScalarValue|null {
 if(language==="de"&&typeof input==="string"&&(type==="IFCQUANTITYLENGTH"||type==="IFCQUANTITYAREA"||type==="IFCQUANTITYVOLUME"||type==="IFCCOUNTMEASURE"||type==="IFCLENGTHMEASURE"||type==="IFCAREAMEASURE"||type==="IFCVOLUMEMEASURE"||type==="IFCPLANEANGLEMEASURE"||type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"||type==="IFCMASSMEASURE"||type==="IFCNORMALISEDRATIOMEASURE"||type==="IFCPOSITIVELENGTHMEASURE"||type==="IFCREAL")&&/^[+-]?[0-9]+,[0-9]*(?:[eE][+-]?[0-9]+)?$/u.test(input))input=input.replace(",",".");

 if(type==="IFCQUANTITYLENGTH"||type==="IFCQUANTITYAREA"||type==="IFCQUANTITYVOLUME"){try{const real=input.replace(/^([+]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:type==="IFCQUANTITYLENGTH"?"quantity-length":type==="IFCQUANTITYAREA"?"quantity-area":"quantity-volume",value:real})}catch{return null}}
 if(type==="IFCIDENTIFIER"){try{return validatePrivateScalar({kind:"identifier",value:input})}catch{return null}}
 if(type==="IFCTHERMODYNAMICTEMPERATUREMEASURE"){try{const real=input.replace(/^([+-]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:"temperature",value:real})}catch{return null}} if(type==="IFCMASSMEASURE"){try{const real=input.replace(/^([+-]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:"mass",value:real})}catch{return null}}
 if(type==="IFCPLANEANGLEMEASURE"){try{const real=input.replace(/^([+-]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:"angle",value:real})}catch{return null}}
 if(type==="IFCVOLUMEMEASURE"){try{const real=input.replace(/^([+-]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:"volume",value:real})}catch{return null}}
 if(type==="IFCAREAMEASURE"){try{const real=input.replace(/^([+-]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:"area",value:real})}catch{return null}}
 if(type==="IFCLENGTHMEASURE"){try{const real=input.replace(/^([+-]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:"length",value:real})}catch{return null}}
 if(type==="IFCNORMALISEDRATIOMEASURE"){try{const real=input.replace(/^([+-]?[0-9]+)([eE][+-]?[0-9]+)?$/u,"$1.$2");return validatePrivateScalar({kind:"normalised-ratio",value:real})}catch{return null}}
 if(type==="IFCCOUNTMEASURE"){try{return validatePrivateScalar({kind:"count",value:input})}catch{return null}}
 if(type==="IFCPOSITIVELENGTHMEASURE"){try{const result=validatePrivateScalar({kind:"positive-length",value:input});return Number.isFinite(Number(result.value))?result:null}catch{return null}}
 if(type==="IFCREAL"){try{return validatePrivateScalar({kind:"real",value:input})}catch{return null}}
 if(type==="IFCTEXT")return typeof input==="string"&&input.length<=32767&&input.isWellFormed()?{kind:"text",value:input}:null;
 if(type==="IFCLOGICAL")return input==="T"||input==="F"||input==="U"?{kind:"logical",value:input}:null;
 if(type==="IFCBOOLEAN")return input==="T"?{kind:"boolean",value:true}:input==="F"?{kind:"boolean",value:false}:null;
 if(type!=="IFCINTEGER"||typeof input!=="string"||input.length<1||input.length>20||! /^(?:0|-?[1-9][0-9]*)$/u.test(input))return null;
 const n=BigInt(input);if(n< -9223372036854775808n||n>9223372036854775807n)return null;
 return {kind:"integer",value:input};
}
