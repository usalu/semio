import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/",proto=root+"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/";
const core=root+"🔎️details/✏️edit/private_label.ts",owner4=root+"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts",owner2=root+"🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
const pins:Record<string,string>={[core]:"1ae1d7280640309ec9e1b872d73c46248a2a6f28d7b4676e8bf62c29de87f928",[owner4]:"c2acb911305cee5b8ba3c77ababf16768704c3ca40e0eb3cb7aed9c3dbbf64ad",[owner2]:"3e616ef5d1e6f6cb11612744b48603c87ca802af351a424b63ee3b04d3a88742",[proto+"edition.ts"]:"b5a2f5977b1729597b0ce90ad70cf4f6234558b1deeef0f50f279928655a994f",[proto+"edition-worker.ts"]:"d1e822c39f52dc5486207eca4da9f6c76ce8a553ac5da7b9fdbf4b0861911297",[proto+"edition-source.ts"]:"89d19cc90530fbee302aa16a745bcda4e3f6e3bc2a4f0c81abc2d45b48972716",[proto+"source-edits.ts"]:"b4d035b8b6609125802813a47cca2c01d4d640e4a6f0882b457ca170791bf0c1",[proto+"draft-replay.ts"]:"5b5beaf7e5315a8f4d6cb5864e964a75f2876fd76bac1df19cf761db70e0839d",[proto+"earlier-property-panel.ts"]:"7a88e14c2d69ec23e25f96159d6ef4a7e652ee8aaf1446fc548476fb26fa65a3",[proto+"earlier-property-scalar-ui.ts"]:"03d617f61886e33a3ce013db64407a189e673c710b32c7b2a743bbfc34e25b6b"};
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("text anchor: "+before.slice(0,120));return s.replace(before,after);};
const extend=(s:string)=>s.replaceAll('"IFCBOOLEAN"|"IFCINTEGER"','"IFCBOOLEAN"|"IFCINTEGER"|"IFCTEXT"').replaceAll('"IFCBOOLEAN" | "IFCINTEGER"','"IFCBOOLEAN" | "IFCINTEGER" | "IFCTEXT"');
const updates=new Map<string,string>();
for(const [file,pin] of Object.entries(pins)){
 let s=readFileSync(file,"utf8");if(createHash("sha256").update(s).digest("hex")!==pin)throw Error("R160 text preimage changed: "+file);
 if(file===core){
  s=extend(s);
  s=replace(s,'if(!typed || typed.name.toUpperCase()!==expected || typed.items.length!==1)', 'if(!typed || typed.name.length>64 || typed.name.toUpperCase()!==expected || typed.items.length!==1)');
  s=replace(s,'expected==="IFCLABEL"?"STRING":expected==="IFCBOOLEAN"?"BOOLEAN":"INTEGER"', '(expected==="IFCLABEL"||expected==="IFCTEXT")?"STRING":expected==="IFCBOOLEAN"?"BOOLEAN":"INTEGER"');
  s=replace(s,'if(expected==="IFCLABEL"){const text=graph.values.text(typed.items[0]);if(text===undefined)throw Error("ifc.label.type");validateLabelPayload({value:text},graph.standard);value=text;}', 'if(expected==="IFCLABEL"||expected==="IFCTEXT"){const text=graph.values.text(typed.items[0]);if(text===undefined)throw Error("ifc.label.type");if(expected==="IFCLABEL")validateLabelPayload({value:text},graph.standard);else validatePrivateScalar({kind:"text",value:text});value=text;}');
  s=replace(s,'expected==="IFCBOOLEAN"?{kind:"boolean" as const,value:proof.value==="T"}:{kind:"integer" as const,value:proof.value}', 'expected==="IFCBOOLEAN"?{kind:"boolean" as const,value:proof.value==="T"}:expected==="IFCTEXT"?{kind:"text" as const,value:proof.value}:{kind:"integer" as const,value:proof.value}');
  s=replace(s,'export type PrivateScalarValue={kind:"boolean";value:boolean}|{kind:"integer";value:string};','export type PrivateScalarValue={kind:"boolean";value:boolean}|{kind:"integer";value:string}|{kind:"text";value:string};');
  s=replace(s,'if(kind==="boolean"&&typeof value==="boolean")return{kind,value};','if(kind==="boolean"&&typeof value==="boolean")return{kind,value};if(kind==="text"&&typeof value==="string"){if(value.length>32767)throw Error("ifc.text.length");if(!value.isWellFormed())throw Error("ifc.text.unicode");return{kind,value};}');
 }else if(file===owner4||file===owner2){
  const is4=file===owner4;s=extend(s);
  s=replace(s,'expected.kind==="boolean"?"IFCBOOLEAN":"IFCINTEGER"','expected.kind==="boolean"?"IFCBOOLEAN":expected.kind==="text"?"IFCTEXT":"IFCINTEGER"');
  s=replace(s,is4?'item?.kind!=="integer"||item.value.toString()!==expected.value':'item?.kind!=="int"||item.value.toString()!==expected.value',is4?'expected.kind==="text"?item?.kind!=="string"||item.value!==expected.value:item?.kind!=="integer"||item.value.toString()!==expected.value':'expected.kind==="text"?item?.kind!=="str"||item.value!==expected.value:item?.kind!=="int"||item.value.toString()!==expected.value');
  s=replace(s,is4?':{kind:"typedValue",value:{name:"IFCINTEGER",items:[{kind:"integer",value:BigInt(next.value)}]}}':':{kind:"typed",typeName:"IFCINTEGER",values:[{kind:"int",value:BigInt(next.value)}]}',is4?':next.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:next.value}]}}:{kind:"typedValue",value:{name:"IFCINTEGER",items:[{kind:"integer",value:BigInt(next.value)}]}}':':next.kind==="text"?{kind:"typed",typeName:"IFCTEXT",values:[{kind:"str",value:next.value}]}:{kind:"typed",typeName:"IFCINTEGER",values:[{kind:"int",value:BigInt(next.value)}]}');
  s=replace(s,'value.kind==="boolean"?"IFCBOOLEAN":"IFCINTEGER"','value.kind==="boolean"?"IFCBOOLEAN":value.kind==="text"?"IFCTEXT":"IFCINTEGER"');
 }else if(file.endsWith("/edition.ts")){
  s=extend(s);s=replace(s,'expected!=="IFCBOOLEAN"&&expected!=="IFCINTEGER"','expected!=="IFCBOOLEAN"&&expected!=="IFCINTEGER"&&expected!=="IFCTEXT"');
  s=replace(s,'value.kind!==(expected==="IFCBOOLEAN"?"boolean":"integer")','value.kind!==(expected==="IFCBOOLEAN"?"boolean":expected==="IFCTEXT"?"text":"integer")');
 }else if(file.endsWith("/edition-worker.ts")){
  s=extend(s);s=replace(s,'expected!=="IFCBOOLEAN"&&expected!=="IFCINTEGER"','expected!=="IFCBOOLEAN"&&expected!=="IFCINTEGER"&&expected!=="IFCTEXT"');
  s=replace(s,'const value=validatePrivateScalar(edit.value);return await owner.setPrivateScalar', 'const value=validatePrivateScalar(edit.value);if(value.kind==="text"){const encoded=writeIfcStepValue({kind:"string",value:value.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw Error("ifc.text.exchange-length");}return await owner.setPrivateScalar');
 }else if(file.endsWith("/edition-source.ts")){
  s=replace(s,':{kind:"typedValue",value:{name:"IFCINTEGER",items:[{kind:"integer",value:BigInt(change.value.value)}]}}',':change.value.kind==="text"?{kind:"typedValue",value:{name:"IFCTEXT",items:[{kind:"string",value:change.value.value}]}}:{kind:"typedValue",value:{name:"IFCINTEGER",items:[{kind:"integer",value:BigInt(change.value.value)}]}}');
 }else if(file.endsWith("/source-edits.ts")){
  s=replace(s,'"typed-boolean" | "typed-integer" | undefined','"typed-boolean" | "typed-integer" | "typed-text" | undefined');
  s=replace(s,'if(value.value.name==="IFCLABEL"&&item?.kind==="string")return "typed-label";','if(value.value.name==="IFCLABEL"&&item?.kind==="string")return "typed-label";if(value.value.name==="IFCTEXT"&&item?.kind==="string")return "typed-text";');
 }else if(file.endsWith("/draft-replay.ts")){
  s='import {writeIfcStepValue} from "../🚪️io/step-values.ts";\n'+s;
  s=replace(s,'record.kind==="integer"&&typeof record.value==="string"?parseScalarDraft("IFCINTEGER",record.value):null', 'record.kind==="integer"&&typeof record.value==="string"?parseScalarDraft("IFCINTEGER",record.value):record.kind==="text"&&typeof record.value==="string"?parseScalarDraft("IFCTEXT",record.value):null');
  s=replace(s,'      if(!value)throw invalidCommand();','      if(!value)throw invalidCommand();if(value.kind==="text"){const encoded=writeIfcStepValue({kind:"string",value:value.value});if(new TextEncoder().encode(encoded.slice(1,-1)).byteLength>32767)throw invalidCommand();}');
 }else if(file.endsWith("/earlier-property-panel.ts")){
  s=extend(s);
  s=replace(s,'row.value.type==="IFCBOOLEAN"||row.value.type==="IFCINTEGER"', 'row.value.type==="IFCBOOLEAN"||row.value.type==="IFCINTEGER"||row.value.type==="IFCTEXT"');
  s=replace(s,'textField.hidden=!row||!!kind;', 'textField.hidden=!row||!!kind&&kind!=="IFCTEXT";');
  s=replace(s,'"ifc.scalar.input","ifc.scalar.range","ifc.scalar.type"', '"ifc.text.length","ifc.text.unicode","ifc.text.exchange-length","ifc.scalar.input","ifc.scalar.range","ifc.scalar.type"');
 }else if(file.endsWith("/earlier-property-scalar-ui.ts")){
  s=replace(s,'export type EarlierScalarValue={kind:"boolean";value:boolean}|{kind:"integer";value:string};','export type EarlierScalarValue={kind:"boolean";value:boolean}|{kind:"integer";value:string}|{kind:"text";value:string};');
  s=replace(s,' if(type==="IFCBOOLEAN")', ' if(type==="IFCTEXT")return typeof input==="string"&&input.length<=32767&&input.isWellFormed()?{kind:"text",value:input}:null;\n if(type==="IFCBOOLEAN")');
 }
 updates.set(resolve(file),s);
}
export {updates,pins};
export const digest=createHash("sha256").update(JSON.stringify([...updates].map(([file,text])=>[file,createHash("sha256").update(text).digest("hex")]))).digest("hex");
export function register(){const escaped=[...updates.keys()].map(file=>Array.from(file,ch=>"\\^$.*+?()[]{}|".includes(ch)?String.fromCharCode(92)+ch:ch).join(""));plugin({name:"earlier-text-shadow",setup(build){build.onLoad({filter:new RegExp("^(?:"+escaped.join("|")+")$","u")},args=>({contents:updates.get(args.path)!,loader:"ts",resolveDir:dirname(args.path)}));}});}
