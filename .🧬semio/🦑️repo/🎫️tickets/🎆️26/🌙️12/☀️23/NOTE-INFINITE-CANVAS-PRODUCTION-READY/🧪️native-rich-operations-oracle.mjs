import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import Ajv from "ajv";
import _ from "lodash";
const root = ".\u{1f9ec}semio/\u{1f991}\uFE0Frepo/\u{1f3ab}\uFE0Ftickets/\u{1f386}\uFE0F26/\u{1f319}\uFE0F12/\u2600\uFE0F23/NOTE-INFINITE-CANVAS-PRODUCTION-READY/";
const corpus = JSON.parse(await readFile(root + "\u{1f9eb}\uFE0Fnative-rich-operations.json", "utf8"));
const schema = {type:"object",required:["version","coordinate","rules","cases"],properties:{version:{const:1},cases:{type:"array",minItems:7,items:{type:"object",required:["id","original","steps","limit","finish","expected","undo"],properties:{id:{type:"string"},original:{type:"array",minItems:1},steps:{type:"array"},limit:{type:"integer",minimum:0},finish:{enum:["commit","cancel"]},expected:{type:"array"},undo:{type:"integer"}}}}}};
const validate = new Ajv().compile(schema); assert(validate(corpus),JSON.stringify(validate.errors));
function atoms(paragraphs) { return paragraphs.map(p=>({meta:_.omit(p,"runs"),chars:p.runs.flatMap(r=>Array.from(r.text,ch=>({ch,attrs:_.omit(r,"text")})))})); }
function restore(paragraphs) { return paragraphs.map(p=>{const runs=[]; for(const item of p.chars){const last=runs.at(-1); if(last && _.isEqual(_.omit(last,"text"),item.attrs))last.text+=item.ch; else runs.push({text:item.ch,..._.cloneDeep(item.attrs)});} if(!runs.length)runs.push({text:""}); return {runs,..._.cloneDeep(p.meta)};}); }
function plain(doc) { return doc.map(p=>p.chars.map(x=>x.ch).join("")).join("\n"); }
function replace(doc,step) {
 const [a,x]=step.from,[b,y]=step.to; assert(a>=0&&a<=b&&b<doc.length&&x>=0&&x<=doc[a].chars.length&&y>=0&&y<=doc[b].chars.length&&(a!==b||x<=y));
 const left=doc[a].chars.slice(0,x), right=doc[b].chars.slice(y); const inherit=_.cloneDeep((doc[a].chars[x-1]??doc[a].chars[x])?.attrs??{});
 const chunks=step.insert.split("\n").map(text=>Array.from(text,ch=>({ch,attrs:_.cloneDeep(inherit)})));
 const inserted=chunks.map((chars,i)=>({meta:_.cloneDeep(doc[a].meta),chars}));
 for(let i=1;i<inserted.length;i++) if(inserted[i].meta.kind==="check") inserted[i].meta.checked=false;
 inserted[0].chars=[...left,...inserted[0].chars]; inserted.at(-1).chars.push(...right);
 return [...doc.slice(0,a),...inserted,...doc.slice(b+1)];
}
for(const c of corpus.cases) {let draft=atoms(c.original); for(const s of c.steps){const candidate=replace(draft,s);const rejected=Buffer.byteLength(plain(candidate),"utf8")>c.limit; assert.equal(rejected,!!s.rejected,c.id+" credit decision");if(!rejected)draft=candidate;}const actual=c.finish==="cancel"?c.original:restore(draft); assert.deepEqual(actual,c.expected,c.id); const undo=c.finish==="commit"&&!_.isEqual(actual,c.original)?[_.cloneDeep(c.original)]:[];assert.equal(undo.length,c.undo,c.id+" undo count");if(undo.length)assert.deepEqual(undo.pop(),c.original,c.id+" undo restores original");}
console.log("Validated "+corpus.cases.length+" rich transaction cases with AJV and Lodash scalar-atom oracle");
