import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),stage=join(g,"bim-worker-replacement-envelope-stage");
const hash=(x:string|Uint8Array)=>Bun.SHA256.hash(x,"hex");
const base=readFileSync(join(g,"bim-initial-registration-b5b48626ad1f04ead876.json"));
if(hash(base)!=="b5b48626ad1f04ead8768a0f3f6cd9617cf344a1aa4aeed699c8f3a2a0ef2c5d")throw Error("parent");
const prefix="🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🔁️replacement/📦️candidate/";
const text={type:"string",minLength:1,maxLength:512},uuid={type:"string",pattern:"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$"},num={type:"integer",minimum:0,maximum:9007199254740991};
const obj=(required:string[],properties:object)=>({type:"object",additionalProperties:false,required,properties});
const binding={oneOf:[
 obj(["kind","path","dataClass"],{kind:{const:"folder"},path:text,dataClass:{const:"persistedLocalOnly"}}),
 obj(["kind","dataClass"],{kind:{const:"browser"},dataClass:{const:"persistedLocalOnly"},key:text,epoch:num}),
 obj(["kind","baseUrl","spaceId","dataClass"],{kind:{const:"hub"},baseUrl:text,spaceId:text,dataClass:{const:"persistedShared"},requestedSurfaceId:text}),
 obj(["kind","dataClass"],{kind:{const:"ephemeral"},dataClass:{const:"ephemeralLocalOnly"}}),
 obj(["kind","dataClass"],{kind:{const:"ephemeral"},dataClass:{const:"ephemeralShared"},lane:{enum:["preview","presence"]}})
]};
const grants=["maximumItems","maximumCopyBytes","maximumCapacityBytes","maximumReleaseBytes","maximumDepth"];
const schema={$schema:"http://json-schema.org/draft-07/schema#",title:"Closed replacement candidate open",...obj(["kind","clientInstanceId","documentId","schema","actor","actorIdentityGrant","bindings"],{kind:{const:"open"},clientInstanceId:uuid,documentId:text,schema:text,actor:text,actorIdentityGrant:obj(grants,Object.fromEntries(grants.map(x=>[x,num]))),bindings:{type:"array",maxItems:16,items:binding},watchExternal:{type:"boolean"},packSchemaHash:{type:"array",minItems:32,maxItems:32,items:{type:"integer",minimum:0,maximum:255}}})};
const parser=`//! 📦 Closed candidate-open validation before Worker replacement custody.
type Shape={$schema?:string;title?:string;type?:string;const?:unknown;enum?:unknown[];oneOf?:Shape[];required?:string[];properties?:Record<string,Shape>;additionalProperties?:boolean;items?:Shape;minItems?:number;maxItems?:number;minLength?:number;maxLength?:number;minimum?:number;maximum?:number;pattern?:string};
const schema:Shape=${JSON.stringify(schema)};
function valid(s:Shape,v:unknown):boolean {
 if(s.oneOf)return s.oneOf.filter(x=>valid(x,v)).length===1;
 if(s.const!==undefined&&v!==s.const||s.enum&&!s.enum.includes(v))return false;
 if(s.type==="object"){if(typeof v!=="object"||v===null||Array.isArray(v))return false;const o=v as Record<string,unknown>,p=s.properties??{};return (s.required??[]).every(k=>Object.hasOwn(o,k))&&Object.keys(o).every(k=>Object.hasOwn(p,k)&&valid(p[k]!,o[k]));}
 if(s.type==="array")return Array.isArray(v)&&v.length>=(s.minItems??0)&&v.length<=(s.maxItems??Infinity)&&v.every(x=>valid(s.items!,x));
 if(s.type==="string")return typeof v==="string"&&Array.from(v).length>=(s.minLength??0)&&Array.from(v).length<=(s.maxLength??Infinity)&&(!s.pattern||new RegExp(s.pattern,"u").test(v));
 if(s.type==="integer")return typeof v==="number"&&Number.isSafeInteger(v)&&v>=(s.minimum??-Infinity)&&v<=(s.maximum??Infinity);
 if(s.type==="boolean")return typeof v==="boolean";
 return true;
}
type Control=Readonly<{candidateClientId:string;scope:Readonly<{kind:"local"|"hub";documentId:string;spaceId?:string}>}>;
type Candidate=Readonly<{kind:"open";clientInstanceId:string;documentId:string;bindings:readonly Readonly<{kind:string;spaceId?:string}>[]}>;
/** 🛂 Checks a candidate against its already-validated exact control scope. */
export function parseReplacementCandidateOpenV1(value:unknown,control:Control):Candidate {
 if(!valid(schema,value))throw Error("replacement candidate: invalid closed schema");
 const candidate=value as Candidate,hubs=candidate.bindings.filter(x=>x.kind==="hub");
 if(candidate.clientInstanceId!==control.candidateClientId||candidate.documentId!==control.scope.documentId||hubs.length>1||control.scope.kind==="local"&&hubs.length!==0||control.scope.kind==="hub"&&(hubs.length!==1||hubs[0]!.spaceId!==control.scope.spaceId))throw Error("replacement candidate: scope mismatch");
 return candidate;
}
`;
const rows=JSON.parse(base.toString()).changes;mkdirSync(stage,{recursive:true});const changes=[];
for(const [path,content] of [[prefix+"🧬️.json",JSON.stringify(schema,null,2)+"\n"],[prefix+"🟦️.ts",parser]]){
 if(rows.some((x:{path:string})=>x.path===path))throw Error("parent overlap");
 const after=hash(content);writeFileSync(join(stage,after),content);changes.push({path,before:null,after,source:"object"});
}
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes},null,2)+"\n";
writeFileSync(join(stage,"review.json"),review);console.log(JSON.stringify({parent:hash(base),review:hash(review),changes}));
