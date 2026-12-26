/** 🔣️ Forms JSON transport projects literal intrinsic fields independently of snapshot storage. */
import { decodeJsonSyntax, type JsonSyntaxNode } from "../../../../../../../../../../../../../🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/📦️packages/🟦️typescript/🟦️.ts";
import type { DslValue, FormExpr, FormQuestion, FormStep } from "../../../../🧬️schema/🧱️form-model/🟦️.ts";
import{parseCondition,parseFormsDefinition,type FormsDefinition}from"../../../../🧬️schema/📝️definition/🟦️.ts";
import{parseFormsResponse,type FormsResponse}from"../../../../🧬️schema/📨️response/🟦️.ts";
import{parseFormsArtifact,type FormsArtifact}from"../../../../🧬️schema/🟦️.ts";
import{type FormsDiff,type FormsQuestionsDelta}from"../../../../🧬️schema/🔺️diff/🟦️.ts";
import type{BlockField}from"../../../../🧬️schema/🧬️mutations/🎛️change-block-field/🦠️mutation/🟦️.ts";
import{parseFormsValue}from"../../../../🧬️schema/🌱️value/🟦️.ts";
import {binary64,binary64Value} from "@semio-tech/framework/value/ieee754";
import{parseSchemaRecord}from"@semio-tech/framework/schema/record";

/** 🌱️ Decode the JSON primitive domain without treating tagged snapshot values as JSON. */
export function parseFormsJsonValue(input:unknown):DslValue{
 let result:DslValue|undefined;const active=new Set<object>(),pending:({input:unknown;put:(value:DslValue)=>void}|{close:object})[]=[{input,put:value=>{result=value}}];
 while(pending.length){const frame=pending.pop()!;if("close"in frame){active.delete(frame.close);continue;}const value=frame.input,put=frame.put;
  if(value===null){put({kind:"null"});continue;}switch(typeof value){case"bigint":put(value>=0n?{kind:"unsigned",value}:{kind:"signed",value});continue;case"boolean":put({kind:"boolean",value});continue;case"string":put({kind:"text",value});continue;case"number":if(!Number.isFinite(value))throw Error("invalid JSON number");put(Number.isSafeInteger(value)&&!Object.is(value,-0)?value>=0?{kind:"unsigned",value:BigInt(value)}:{kind:"signed",value:BigInt(value)}:{kind:"float",value:binary64(value)});continue;case"object":break;default:throw Error("invalid JSON value");}
  if(active.has(value as object))throw Error("cyclic JSON value");active.add(value as object);pending.push({close:value as object});
  if(Array.isArray(value)){const items:DslValue[]=new Array(value.length);put({kind:"array",items});for(let i=value.length-1;i>=0;i--)pending.push({input:value[i],put:next=>{items[i]=next}});}
  else{if(Object.getPrototypeOf(value)!==Object.prototype&&Object.getPrototypeOf(value)!==null)throw Error("invalid JSON object");const keys=Object.keys(value as object),members:{name:string;value:DslValue}[]=new Array(keys.length);put({kind:"object",members});for(let i=keys.length-1;i>=0;i--){const name=keys[i]!;pending.push({input:(value as Record<string,unknown>)[name],put:next=>{members[i]={name,value:next}}});}}
 }return parseFormsValue(result);
}

/** 🧵️ Emit exact integer lexemes and ordered members into the declared JSON transport. */
export function formsValueJson(input:DslValue):string{
 const value=parseFormsValue(input),out:string[]=[],pending:(DslValue|string)[]=[value];
 while(pending.length){const next=pending.pop()!;if(typeof next==="string"){out.push(next);continue;}switch(next.kind){case"null":out.push("null");break;case"boolean":out.push(next.value?"true":"false");break;case"unsigned":case"signed":out.push(String(next.value));break;case"float":out.push(JSON.stringify(binary64Value(next.value)));break;case"text":out.push(JSON.stringify(next.value));break;case"bytes":out.push("[",Array.from(next.value,String).join(","),"]");break;case"array":out.push("[");pending.push("]");for(let i=next.items.length-1;i>=0;i--){pending.push(next.items[i]!);if(i)pending.push(",");}break;case"object":out.push("{");pending.push("}");for(let i=next.members.length-1;i>=0;i--){const member=next.members[i]!;pending.push(member.value,":",JSON.stringify(member.name));if(i)pending.push(",");}break;}}
 return out.join("");
}

/** 🔍️ A JavaScript JSON projection is used only at the JSON transport boundary. */
export function formsValueJsonProjection(value:DslValue):unknown{return JSON.parse(formsValueJson(value));}

function mapCondition(input:unknown,map:(value:unknown)=>unknown):unknown{
 let result:unknown;const pending:({input:unknown;put:(value:unknown)=>void}|{close:object})[]=[{input,put:value=>{result=value}}],active=new Set<object>();
 while(pending.length){const frame=pending.pop()!;if("close"in frame){active.delete(frame.close);continue;}const source=frame.input;if(!source||typeof source!=="object"||Array.isArray(source)||active.has(source)||!("kind"in source))throw Error("invalid-condition");active.add(source);pending.push({close:source});const put=frame.put;
  switch(source.kind){case"const":{const row=parseSchemaRecord(source,["kind","value"]);put({kind:"const",value:map(row.value)});break;}case"var":put({...parseSchemaRecord(source,["kind","name"])});break;
  case"eq":case"greater":case"less":case"contains":case"add":case"subtract":case"multiply":case"divide":{const row=parseSchemaRecord(source,["kind","left","right"]),next:Record<string,unknown>={kind:source.kind};put(next);pending.push({input:row.right,put:value=>{next.right=value}},{input:row.left,put:value=>{next.left=value}});break;}
  case"truthy":case"not":{const row=parseSchemaRecord(source,["kind","expr"]),next:Record<string,unknown>={kind:source.kind};put(next);pending.push({input:row.expr,put:value=>{next.expr=value}});break;}
  case"and":case"or":case"concat":{const row=parseSchemaRecord(source,["kind","items"]);if(!Array.isArray(row.items))throw Error("invalid-condition");const items:unknown[]=new Array(row.items.length);put({kind:source.kind,items});for(let i=row.items.length-1;i>=0;i--)pending.push({input:row.items[i],put:value=>{items[i]=value}});break;}default:throw Error("invalid-condition");
  }
 }return result;
}
/** 🌳️ Decode JSON literal constants in the authored condition language. */
export function parseFormsJsonCondition(value:unknown):FormExpr{return parseCondition(mapCondition(value,parseFormsJsonValue));}
/** 🌳️ Project only literal constants into JSON, retaining condition structure. */
export function formsConditionJson(value:FormExpr):unknown{return mapCondition(value,item=>formsValueJsonProjection(item as DslValue));}

/** 💯️ Decode the literal correct answer of a JSON score. */
export function parseFormsJsonScore(value:unknown):unknown{const row=parseSchemaRecord(value,["points","correct"]);return{points:row.points,correct:parseFormsJsonValue(row.correct)};}
/** 💯️ Project the literal correct answer of a score into JSON. */
export function formsScoreJson(value:{points:number;correct:DslValue}):unknown{return{points:value.points,correct:formsValueJsonProjection(value.correct)};}

function decodeQuestion(value:unknown):Record<string,unknown>{
 if(!value||typeof value!=="object"||Array.isArray(value))throw Error("invalid question");const row={...value}as Record<string,unknown>;
 if(Object.hasOwn(row,"default"))row.default=parseFormsJsonValue(row.default);
 if(Object.hasOwn(row,"params"))row.params=parseFormsJsonValue(row.params);
 if(Object.hasOwn(row,"condition"))row.condition=parseFormsJsonCondition(row.condition);
 if(Object.hasOwn(row,"expression"))row.expression=parseFormsJsonCondition(row.expression);
 if(Object.hasOwn(row,"score"))row.score=parseFormsJsonScore(row.score);return row;
}
/** ❓️ Decode a JSON authoring question into the one canonical owned model. */
export function parseFormsJsonQuestion(value:unknown):FormQuestion{return parseFormsDefinition({steps:[{id:"step",title:"",blocks:[decodeQuestion(value)]}]}).steps[0]!.blocks[0]!;}
/** ❓️ Project literal question payloads for JSON file transport. */
function projectQuestion(value:FormQuestion,map:(value:DslValue)=>unknown):Record<string,unknown>{return{...value,...(value.default===undefined?{}:{default:map(value.default)}),...(value.params===undefined?{}:{params:map(value.params)}),...(value.condition===undefined?{}:{condition:mapCondition(value.condition,item=>map(item as DslValue))}),...(value.expression===undefined?{}:{expression:mapCondition(value.expression,item=>map(item as DslValue))}),...(value.score===undefined?{}:{score:{points:value.score.points,correct:map(value.score.correct)}})};}
export function formsQuestionJson(value:FormQuestion):Record<string,unknown>{return projectQuestion(value,formsValueJsonProjection);}
/** 📝️ Decode a declared JSON form definition. */
export function parseFormsJsonDefinition(value:unknown):FormsDefinition{
 const row=parseSchemaRecord(value,["steps","description","welcome","thanks","settings","results","theme"]);if(!Array.isArray(row.steps))throw Error("invalid steps");return parseFormsDefinition({...row,steps:row.steps.map(value=>{const step=parseSchemaRecord(value,["id","title","description","blocks","condition"]);if(!Array.isArray(step.blocks))throw Error("invalid blocks");return{...step,...(Object.hasOwn(step,"condition")?{condition:parseFormsJsonCondition(step.condition)}:{}),blocks:step.blocks.map(decodeQuestion)};})});
}
/** 📝️ Project the definition's literal payloads into JSON. */
function projectDefinition(value:FormsDefinition,map:(value:DslValue)=>unknown):Record<string,unknown>{return{...value,steps:value.steps.map(step=>projectStep(step,map))};}
export function formsDefinitionJson(value:FormsDefinition):unknown{return projectDefinition(value,formsValueJsonProjection);}
/** 📄️ Project one page's literal payloads into JSON. */
function projectStep(step:FormStep,map:(value:DslValue)=>unknown):unknown{return{...step,...(step.condition===undefined?{}:{condition:mapCondition(step.condition,item=>map(item as DslValue))}),blocks:step.blocks.map(question=>projectQuestion(question,map))};}
function formsStepJson(step:FormStep):unknown{return projectStep(step,formsValueJsonProjection);}
/** 📨️ Decode literal JSON answer payloads into intrinsic values. */
export function parseFormsJsonResponse(value:unknown):FormsResponse{
 const row=parseSchemaRecord(value,["id","submittedAt","definitionVersion","answers"]);if(!Array.isArray(row.answers))throw Error("invalid answers");return parseFormsResponse({...row,answers:row.answers.map(value=>{const answer=parseSchemaRecord(value,["questionId","label","kind","value"]);return{...answer,value:parseFormsJsonValue(answer.value)};})});
}
/** 📨️ Project answer values for the JSON response transport. */
function projectResponse(value:FormsResponse,map:(value:DslValue)=>unknown):Record<string,unknown>{return{...value,answers:value.answers.map(answer=>({...answer,value:map(answer.value)}))};}
export function formsResponseJson(value:FormsResponse):unknown{return projectResponse(value,formsValueJsonProjection);}
export function decodeDocument(value:unknown):Record<string,unknown>{
 const row={...parseSchemaRecord(value,["schema","id","version","title","definition","responses","structure","results"])};
 if(Object.hasOwn(row,"definition"))row.definition=parseFormsJsonDefinition(row.definition);
 if(Object.hasOwn(row,"responses")){if(!Array.isArray(row.responses))throw Error("invalid responses");row.responses=row.responses.map(parseFormsJsonResponse);}return row;
}
/** 🪪️ Decode the explicit Forms JSON document transport. */
export function parseFormsJsonArtifact(value:unknown):FormsArtifact{return parseFormsArtifact(decodeDocument(value));}
/** 🪪️ Project only the authored JSON-bearing document fields. */
export function formsArtifactJson(value:FormsArtifact):unknown{return{...value,...(value.definition===undefined?{}:{definition:formsDefinitionJson(value.definition)}),...(value.responses===undefined?{}:{responses:value.responses.map(formsResponseJson)})};}
/** 🔺️ Project one question-field change of a durable delta into JSON. */
function formsBlockFieldJson(change:BlockField):unknown{if(change.value===null)return change;switch(change.field){case"default":case"params":return{...change,value:formsValueJsonProjection(change.value)};case"condition":case"expression":return{...change,value:formsConditionJson(change.value)};case"score":return{...change,value:formsScoreJson(change.value)};default:return change;}}
/** 🔺️ Project the question rows and field changes of a durable question delta into JSON. */
function formsQuestionsDeltaJson(delta:FormsQuestionsDelta):unknown{return{...delta,inserted:delta.inserted.map(({index,row})=>({index,row:formsQuestionJson(row)})),modified:delta.modified.map(({id,patch})=>({id,patch:{...patch,changes:patch.changes.map(formsBlockFieldJson)}}))};}
/** 🔺️ Project the literal payloads of a durable Forms delta into JSON. */
export function formsDiffJson(value:FormsDiff):unknown{return{...value,...(value.steps===undefined?{}:{steps:{...value.steps,inserted:value.steps.inserted.map(({index,row})=>({index,row:formsStepJson(row)})),modified:value.steps.modified.map(({id,patch})=>({id,patch:{...patch,condition:patch.condition===null?null:{value:patch.condition.value===null?null:formsConditionJson(patch.condition.value)},blocks:patch.blocks===null?null:formsQuestionsDeltaJson(patch.blocks)}}))}}),...(value.responses===undefined?{}:{responses:{...value.responses,inserted:value.responses.inserted.map(({index,row})=>({index,row:formsResponseJson(row)}))}})};}

/** 🕹️ Finite authority and scheduling for lossless Forms text decoding. */
export interface FormsJsonReadControl { maximumBytes:number; maximumNodes:number; maximumDepth:number; chunk:number; cancelled:()=>boolean; progress:(value:{bytes:number;nodes:number})=>void; yield:()=>Promise<void> }
/** 🕹️ Default finite text reader authority, overridable by a caller. */
export const defaultFormsJsonReadControl = ():FormsJsonReadControl=>({maximumBytes:16_777_216,maximumNodes:1_000_000,maximumDepth:512,chunk:4096,cancelled:()=>false,progress:()=>{},yield:()=>new Promise(resolve=>setTimeout(resolve,0))});
/** 📖️ Read and validate a full Forms document from lossless JSON text. */
export async function parseFormsJsonArtifactText(text:string,control:FormsJsonReadControl=defaultFormsJsonReadControl()):Promise<FormsArtifact>{return parseFormsJsonArtifact(await readFormsJsonText(text,control));}

/** 🔢️ Decode a JSON number lexeme without rounding representable 64-bit integers. */
export function formsJsonNumber(text:string):number|bigint {
 if (text.length <= 20 && /^-?(0|[1-9]\d*)$/.test(text) && text !== "-0") { const value=BigInt(text); if(value>=-9223372036854775808n && value<=18446744073709551615n && (value>9007199254740991n||value< -9007199254740991n)) return value; }
 const value=Number(text);if(!Number.isFinite(value))throw Error("invalid JSON number");return value;
}

/** 📖️ Read JSON text while retaining 64-bit integer lexemes until intrinsic decoding. */
export async function readFormsJsonText(text:string,control:FormsJsonReadControl):Promise<unknown>{
 const {chunk,cancelled,yield: schedule}=control;const root=await decodeJsonSyntax(text,"Reject",control);let result:unknown, count=0;
 const pending:{node:JsonSyntaxNode;put:(value:unknown)=>void}[]=[{node:root,put:value=>{result=value}}];
 while(pending.length){
  if(cancelled())throw Error("cancelled");
  const {node,put}=pending.pop()!;
  switch(node.kind){case"null":put(null);break;case"boolean":case"string":put(node.value);break;case"number":put(formsJsonNumber(node.text));break;case"array":{const items:unknown[]=new Array(node.items.length);put(items);for(let i=node.items.length-1;i>=0;i--)pending.push({node:node.items[i]!,put:value=>{items[i]=value}});break;}case"object":{const object:Record<string,unknown>={};put(object);for(let i=node.members.length-1;i>=0;i--){const member=node.members[i]!;pending.push({node:member.value,put:value=>{Object.defineProperty(object,member.name,{value,writable:true,enumerable:true,configurable:true})}});}break;}}
  if(++count%chunk===0)await schedule();
 }
 if(cancelled())throw Error("cancelled");
 return result;
}

const rawValue=Symbol("forms-value");
type RawValue={ [rawValue]:DslValue };
const raw=(value:unknown):RawValue=>({[rawValue]:value as DslValue});
function jsonText(value:unknown):string {
 const out:string[]=[],pending:({value:unknown}|{text:string})[]=[{value}];
 while(pending.length){const frame=pending.pop()!;if("text"in frame){out.push(frame.text);continue;}const item=frame.value;
  if(item && typeof item==="object" && rawValue in item){out.push(formsValueJson((item as RawValue)[rawValue]));continue;}
  if(Array.isArray(item)){out.push("[");pending.push({text:"]"});for(let i=item.length-1;i>=0;i--){pending.push({value:item[i]===undefined?null:item[i]});if(i)pending.push({text:","});}continue;}
  if(item && typeof item==="object"){const entries=Object.entries(item).filter(([,entry])=>entry!==undefined);out.push("{");pending.push({text:"}"});for(let i=entries.length-1;i>=0;i--){const [key,entry]=entries[i]!;pending.push({value:entry},{text:":"},{text:JSON.stringify(key)});if(i)pending.push({text:","});}continue;}
  const text=JSON.stringify(item);if(text===undefined)throw Error("invalid JSON value");out.push(text);
 }return out.join("");
}
/** 📝️ Encode a definition directly as JSON text without narrowing intrinsic integers. */
export function formsDefinitionJsonText(value:FormsDefinition):string {
 return jsonText(projectDefinition(value,raw));
}

/** 🪪️ Encode an artifact without narrowing its intrinsic JSON values. */
export function formsArtifactJsonText(value:FormsArtifact):string{return jsonText({...value,definition:projectDefinition(value.definition,raw),responses:value.responses.map(response=>projectResponse(response,raw))});}
/** 📨️ Encode a response and optional report score without narrowing intrinsic values. */
export function formsResponseJsonText(value:FormsResponse,score?:unknown):string{return jsonText({...projectResponse(value,raw),...(score===undefined?{}:{score})});}

function reportValue(input:DslValue):unknown{
 const root=parseFormsValue(input);let result:unknown;const pending:{value:DslValue;put:(value:unknown)=>void}[]=[{value:root,put:value=>{result=value}}];
 while(pending.length){const {value,put}=pending.pop()!;switch(value.kind){case"null":put(null);break;case"boolean":case"text":put(value.value);break;case"signed":case"unsigned":put(value.value>=-9007199254740991n&&value.value<=9007199254740991n?Number(value.value):value.value);break;case"float":put(binary64Value(value.value));break;case"bytes":put(Array.from(value.value));break;case"array":{const items:unknown[]=new Array(value.items.length);put(items);for(let i=value.items.length-1;i>=0;i--)pending.push({value:value.items[i]!,put:next=>{items[i]=next}});break;}case"object":{const object:Record<string,unknown>={};put(object);for(let i=value.members.length-1;i>=0;i--){const member=value.members[i]!;pending.push({value:member.value,put:next=>{Object.defineProperty(object,member.name,{value:next,writable:true,enumerable:true,configurable:true})}});}break;}}}
 return result;
}
/** 📊️ Preserve 64-bit values for exact report equality and text formatting. */
export function formsDefinitionReport(value:FormsDefinition):unknown{return projectDefinition(value,reportValue);}
/** 📊️ Preserve 64-bit values for exact report equality and text formatting. */
export function formsResponseReport(value:FormsResponse):unknown{return projectResponse(value,reportValue);}
