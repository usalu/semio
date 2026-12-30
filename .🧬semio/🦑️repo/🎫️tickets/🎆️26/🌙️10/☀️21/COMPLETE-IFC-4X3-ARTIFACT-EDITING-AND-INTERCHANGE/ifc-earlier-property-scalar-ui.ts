export type EarlierScalarValue={kind:"boolean";value:boolean}|{kind:"integer";value:string};
/** 🔢 Parse an editable scalar using the existing STEP signed-64-bit boundary. */
export function parseScalarDraft(type:string,input:string):EarlierScalarValue|null {
 if(type==="IFCBOOLEAN")return input==="T"?{kind:"boolean",value:true}:input==="F"?{kind:"boolean",value:false}:null;
 if(type!=="IFCINTEGER"||typeof input!=="string"||input.length<1||input.length>20||! /^(?:0|-?[1-9][0-9]*)$/u.test(input))return null;
 const n=BigInt(input);if(n< -9223372036854775808n||n>9223372036854775807n)return null;
 return {kind:"integer",value:input};
}
