import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root="✏️s/🔌️plugins/🧱️block/🧬️schema/🧱️document-fields",changes=[];
function once(s,a,b){if(s.split(a).length!==2)throw Error(`schema anchor changed: ${a}`);return s.replace(a,b)}
function add(path,fn){const old=readFileSync(path,"utf8"),next=fn(old);changes.push(createPatch(path,old,next,"live","proposed"))}
add(`${root}/🔣️.json`,s=>{const json=JSON.parse(s);if(json.$defs.BlockBrepSource||json.$defs.BlockRepresentation.properties.source)throw Error("source schema already exists");json.$defs.BlockBrepSource={type:"object",additionalProperties:false,properties:{schema:{const:"s.stdio.semio@v1/brep"},sourceId:{type:"string",minLength:1,maxLength:256,pattern:"\\S"},unit:{enum:["m","mm"]},frame:{enum:["right-handed-y-up","right-handed-z-up"]},packBase64:{type:"string",minLength:4,maxLength:5464,pattern:"^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$"}},required:["schema","sourceId","unit","frame","packBase64"]};json.$defs.BlockRepresentation.properties.source={anyOf:[{$ref:"#/$defs/BlockBrepSource"},{type:"null"}]};return JSON.stringify(json,null,2)+"\n"});
add(`${root}/🟦️.ts`,s=>{
 s=once(s,'export interface BlockRepresentation{id:string;name:string;meshUrl:string|null;','export interface BlockBrepSource{schema:string;sourceId:string;unit:string;frame:string;packBase64:string}\nexport interface BlockRepresentation{id:string;name:string;meshUrl:string|null;source:BlockBrepSource|null;');
 const anchor='export function parseBlockRepresentation(v:unknown):BlockRepresentation';
 s=once(s,anchor,'export function parseBlockBrepSource(v:unknown):BlockBrepSource{const r=p.row(v);return{schema:p.text(r.schema),sourceId:p.text(r.sourceId),unit:p.text(r.unit),frame:p.text(r.frame),packBase64:p.text(r.packBase64)}}\n'+anchor);
 return once(s,'meshUrl:p.optional(r.meshUrl,p.text),tags:','meshUrl:p.optional(r.meshUrl,p.text),source:p.optional(r.source,parseBlockBrepSource),tags:');
});
add(`${root}/🚪️io/🔣️json/🟦️.ts`,s=>{
 const anchor='export function representation(v:unknown):m.BlockRepresentation';
 s=once(s,anchor,'export function brepSource(v:unknown):m.BlockBrepSource{const r=row(v);return{schema:text(r.schema),sourceId:text(r.sourceId),unit:text(r.unit),frame:text(r.frame),packBase64:text(r.packBase64)}}\n'+anchor);
 return once(s,'meshUrl:optionalText(r.meshUrl),tags:','meshUrl:optionalText(r.meshUrl),source:r.source===undefined||r.source===null?null:brepSource(r.source),tags:');
});
for(const path of ["✏️s/🔌️plugins/🧱️block/🟦️.ts","✏️s/🔌️plugins/🧱️block/📦️packages/🟦️typescript/🟦️.ts","✏️s/🔌️plugins/🧱️block/📦️packages/🟦️typescript/🧬️schema/🧱️document-fields/🟦️.ts",... ["◻️2d","🧊️3d"].map(dim=>`✏️s/🔌️plugins/🧱️block/🗿️artifacts/${dim}/📦️packages/🟦️typescript/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts`)])add(path,s=>{const line=s.match(/^export type \{[^\n]+$/m)?.[0];if(!line||!line.includes("BlockRepresentation"))throw Error(`public type anchor changed: ${path}`);return once(s,line,line.replace(/\bBlockRepresentation\b/,"BlockBrepSource, BlockRepresentation"))});
const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-ts-schema-fragment.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,changes.join(""));console.log(`staged incomplete schema fragment ${out}`);
