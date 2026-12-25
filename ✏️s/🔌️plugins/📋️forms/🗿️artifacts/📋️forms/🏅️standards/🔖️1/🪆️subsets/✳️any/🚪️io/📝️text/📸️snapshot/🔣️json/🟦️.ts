/** 🔣️ Forms JSON transport projects literal intrinsic fields independently of snapshot storage. */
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
  if(value===null){put({kind:"null"});continue;}switch(typeof value){case"boolean":put({kind:"boolean",value});continue;case"string":put({kind:"text",value});continue;case"number":if(!Number.isFinite(value))throw Error("invalid JSON number");put(Number.isSafeInteger(value)&&!Object.is(value,-0)?value>=0?{kind:"unsigned",value:BigInt(value)}:{kind:"signed",value:BigInt(value)}:{kind:"float",value:binary64(value)});continue;case"object":break;default:throw Error("invalid JSON value");}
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
export function formsQuestionJson(value:FormQuestion):Record<string,unknown>{return{...value,...(value.default===undefined?{}:{default:formsValueJsonProjection(value.default)}),...(value.params===undefined?{}:{params:formsValueJsonProjection(value.params)}),...(value.condition===undefined?{}:{condition:formsConditionJson(value.condition)}),...(value.expression===undefined?{}:{expression:formsConditionJson(value.expression)}),...(value.score===undefined?{}:{score:formsScoreJson(value.score)})};}
/** 📝️ Decode a declared JSON form definition. */
export function parseFormsJsonDefinition(value:unknown):FormsDefinition{
 const row=parseSchemaRecord(value,["steps","description","welcome","thanks","settings","results","theme"]);if(!Array.isArray(row.steps))throw Error("invalid steps");return parseFormsDefinition({...row,steps:row.steps.map(value=>{const step=parseSchemaRecord(value,["id","title","description","blocks","condition"]);if(!Array.isArray(step.blocks))throw Error("invalid blocks");return{...step,...(Object.hasOwn(step,"condition")?{condition:parseFormsJsonCondition(step.condition)}:{}),blocks:step.blocks.map(decodeQuestion)};})});
}
/** 📝️ Project the definition's literal payloads into JSON. */
export function formsDefinitionJson(value:FormsDefinition):unknown{return{...value,steps:value.steps.map(formsStepJson)};}
/** 📄️ Project one page's literal payloads into JSON. */
function formsStepJson(step:FormStep):unknown{return{...step,...(step.condition===undefined?{}:{condition:formsConditionJson(step.condition)}),blocks:step.blocks.map(formsQuestionJson)};}
/** 📨️ Decode literal JSON answer payloads into intrinsic values. */
export function parseFormsJsonResponse(value:unknown):FormsResponse{
 const row=parseSchemaRecord(value,["id","submittedAt","definitionVersion","answers"]);if(!Array.isArray(row.answers))throw Error("invalid answers");return parseFormsResponse({...row,answers:row.answers.map(value=>{const answer=parseSchemaRecord(value,["questionId","label","kind","value"]);return{...answer,value:parseFormsJsonValue(answer.value)};})});
}
/** 📨️ Project answer values for the JSON response transport. */
export function formsResponseJson(value:FormsResponse):unknown{return{...value,answers:value.answers.map(answer=>({...answer,value:formsValueJsonProjection(answer.value)}))};}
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
