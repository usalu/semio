import assert from "node:assert/strict";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
const root=resolve(import.meta.dirname,"../../../../../../.."),out=join(import.meta.dirname,"🗑️generated","bim-view-revision-stage");
const sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const paths={parser:"🧰️framework/🔨️modules/🌐️browser-bundle/🪟️view-context/🟦️.ts",entry:"🧰️framework/📦️packages/🟦️typescript/🌐️browser-bundle/🪟️view-context/🟦️.ts",schema:"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🪟️view-context/🧬️schema/🔣️.json",fixture:"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🪟️view-context/🧪️tests/🧫️fixtures/🪟️host-opening-context/🔣️.json"};
const pins={parser:"ae664da3a71831f1ca248001f5d7081d7741ea3582f20b12611141e476652dc7",entry:"141478970f9c233739b3fd96bb85c1ee71ff3bb262588bc4ae33ba9bde83b22f",schema:"d7bd5ab77f2bc3569136a619a8a8ed22092753dd94c0143f87e1a9895c70db52",fixture:"b88eee4c4cf24256ef97707f291cd26871b30afd0afdfc318003275e6a1f7938"};
const read=(key:keyof typeof paths)=>{const bytes=readFileSync(join(root,paths[key]));assert.equal(sha(bytes),pins[key]);return bytes.toString()};
const replace=(s:string,before:string,after:string)=>{assert.equal(s.split(before).length,2,before);return s.replace(before,()=>after)};
let parser=read("parser");
parser=replace(parser,"  readonly viewState: ResolvedPluginViewState;","  readonly viewRevision: string;\n  readonly viewState: ResolvedPluginViewState;");
parser=replace(parser,"/** 📥️ Validates opening identity",`/** 🔢 Validates a canonical positive decimal unsigned 64-bit view revision. */
export function parseBrowserActorViewRevisionV1(value: unknown): string {
  if (typeof value !== "string" || !/^[1-9][0-9]{0,19}$/u.test(value) || (value.length === 20 && value > "18446744073709551615")) throw new Error("browser actor view: invalid revision");
  return value;
}

/** 📥️ Validates opening identity`);
parser=replace(parser,"clientInstanceId,kind,scope,viewState","clientInstanceId,kind,scope,viewRevision,viewState");
parser=replace(parser,"}, viewState: parseResolvedPluginViewState(row.viewState)","}, viewRevision: parseBrowserActorViewRevisionV1(row.viewRevision), viewState: parseResolvedPluginViewState(row.viewState)");
const entry=replace(read("entry"),"export { parseBrowserActorViewStateRequest }","export { parseBrowserActorViewStateRequest, parseBrowserActorViewRevisionV1 }");
const schema=JSON.parse(read("schema")),max="18446744073709551615",below:string[]=[];
for(let i=0;i<max.length;i++){const n=Number(max[i]);if(n>0)below.push(max.slice(0,i)+(n===1?"0":"[0-"+(n-1)+"]")+"[0-9]{"+(max.length-i-1)+"}")}
const pattern="^(?:[1-9][0-9]{0,18}|"+below.filter(x=>!x.startsWith("0")).concat(max).join("|")+")$";
schema.required.push("viewRevision");schema.properties.viewRevision={type:"string",pattern};
const fixture=JSON.parse(read("fixture"));fixture.valid.viewRevision="1";
fixture.invalid.push({name:"missing revision",remove:["viewRevision"]},...(["0","01","18446744073709551616","-1",1].map(value=>({name:"invalid revision "+value,set:{viewRevision:value}}))));
mkdirSync(out,{recursive:true});
const values={parser,entry,schema:JSON.stringify(schema,null,2)+"\n",fixture:JSON.stringify(fixture,null,2)+"\n"};
const changes=Object.entries(values).map(([name,value])=>{const key=name as keyof typeof paths,after=sha(value);writeFileSync(join(out,after),value);return {stage:"host",path:paths[key],before:pins[key],after,source:"object"}});
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes},null,2)+"\n";writeFileSync(join(out,"review.json"),review);console.log(JSON.stringify({pin:sha(review),changes}));
