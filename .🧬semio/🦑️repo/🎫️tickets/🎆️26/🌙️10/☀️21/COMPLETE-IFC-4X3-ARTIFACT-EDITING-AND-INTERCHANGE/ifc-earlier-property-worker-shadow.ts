import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const base="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/";
const owner4=base+"4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts",owner2=base+"🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts";
const worker=base+"🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-worker.ts";
const pins:Record<string,string>={[owner4]:"c8124a97247147dcd70e529f9b0d802456ccae85b23b04cef27592a17729b959",[owner2]:"a5c8d0488568418d425ddf204a6f4d293297613123f704434f1fd432631a5d4c",[worker]:"2013c0691fb39492f768453a2d97fd4c6d46da767daff94d4e8ea1aa1702ac3f"};
const updates=new Map<string,string>(),query=resolve(import.meta.dirname,"ifc-earlier-property-query.ts");
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("property worker anchor: "+before.slice(0,100));return s.replace(before,after);};
for(const [file,pin] of Object.entries(pins)){
 let source=readFileSync(file,"utf8");if(createHash("sha256").update(source).digest("hex")!==pin)throw Error("property worker preimage changed: "+file);
 if(file!==worker){
  const is4=file===owner4,prefix=is4?"ifc4":"ifc2x3",cls=is4?"Ifc4":"Ifc2x3",relative=is4?"../🧬️schema/📐️geometry/📖️reader/🟦️.ts":"../../🧬️schema/📐️geometry/📖️reader/🟦️.ts";
  source=`import {queryEarlierProperties,type PropertyQueryResult} from ${JSON.stringify(query)};\nimport {hostContinuations} from "@semio-tech/framework-async/continuation";\nimport {${cls}GeometryGraph} from ${JSON.stringify(relative)};\n`+source;
  const document=is4?"captured":"captured.document",header=is4?"captured.header":"captured.document.header";
  source=replace(source," get canUndo():boolean",` async readProperties(revision:string,product:bigint,requestId:string,progress:(work:number,limit:number)=>void):Promise<PropertyQueryResult>{
 this.#check(revision);const captured=this.#snapshot,graph=Object.assign(new ${cls}GeometryGraph(${document}),{header:()=>${header}});
 const result=await queryEarlierProperties(graph,{attributes:${prefix}AttributeDeclarations,subtype:${prefix}IsSubtype},{product,requestId,revision},()=>this.revision,new AbortController().signal,()=>hostContinuations.yieldContinuation(),progress);
 this.#check(revision);if(this.#snapshot!==captured)throw Error("ifc.properties.stale");return result;
 }
 get canUndo():boolean`);
 }else{
  source=replace(source,'    setName(revision: string, id: bigint, value: string | null): EditionChange;','    readProperties(revision:string,product:bigint,requestId:string,progress:(work:number,limit:number)=>void):Promise<Extract<EditionMessage,{kind:"properties"}>>;\n    setName(revision: string, id: bigint, value: string | null): EditionChange;');
  source=replace(source,'    if (data.kind === "edit") {','    if (data.kind === "properties") {\n      const result=await editor.owner.readProperties(data.revision,data.product,data.requestId,(work,limit)=>progress("edition-properties",work,limit));\n      worker.postMessage(result);\n    } else if (data.kind === "edit") {');
 }
 updates.set(resolve(file),source);
}
export {pins,updates};
export const postimages=Object.fromEntries([...updates].map(([file,source])=>[file,createHash("sha256").update(source).digest("hex")]));
export function register():void {plugin({name:"earlier-property-worker",setup(build){build.onLoad({filter:/(name-owner|edition-worker)[.]ts$/},args=>{const contents=updates.get(args.path);return contents?{contents,loader:"ts",resolveDir:dirname(args.path)}:undefined;});}});}
