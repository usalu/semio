/** 🧭️ Compare curated menu callsites with verified committed descriptor pairs. */
import {readFileSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import {verifySemanticDescriptorPairBytesV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import cases from "./menu-command-descriptor-cases.json" with {type:"json"};
import schema from "./menu-command-descriptor-cases.schema.json" with {type:"json"};

if(!new Ajv({strict:false}).validate(schema,cases))throw Error("Invalid curated menu case vector");
const root=process.cwd(),digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex"),out=[];
for(const row of cases){
 const source=readFileSync(resolve(root,row.source),"utf8");
 if(!source.includes("Menu::of("))throw Error(`Missing menu source ${row.source}`);
 for(const id of row.commands)if(!["command","destructive_command","command_args"].some(method=>source.includes(`.${method}("${id}"`)))throw Error(`Missing source call ${row.app} ${id}`);
 const dir=join(root,"🌎️hub/🧩️compositions",row.plugin,"🧩️component"),json=readFileSync(join(dir,"🔣️.json")),pack=readFileSync(join(dir,"🛂️.descriptor.semio"));
 let pair;
 try{pair=verifySemanticDescriptorPairBytesV1(json,pack);}catch(error){out.push({...row,status:"pair-refused",reason:String(error),sourceSha256:digest(Buffer.from(source)),jsonSha256:digest(json),packSha256:digest(pack)});continue;}
 const record=JSON.parse(json.toString()),apps=record.manifest.apps.filter((app:any)=>app.id===row.app&&app.role==="editor");
 if(apps.length!==1)throw Error(`Expected exact editor ${row.app}`);
 const app=apps[0],definitions=[...(app.commands??[]),...(app.modes??[]).flatMap((mode:any)=>mode.commands??[])],found=[],missing=[],badLabels=[];
 for(const id of row.commands){const matches=definitions.filter((command:any)=>command.id===id);if(!matches.length){missing.push(id);continue;}found.push(id);if(!matches.some((command:any)=>["en","de"].every(language=>typeof command.label?.native?.[language]==="string"&&command.label.native[language].length>0)))badLabels.push(id);}
 out.push({...row,status:missing.length||badLabels.length?"descriptor-incomplete":"descriptor-covered",found,missing,badLabels,sourceSha256:digest(Buffer.from(source)),jsonSha256:digest(json),packSha256:digest(pack),semanticSha256:pair.semanticSha256});
}
const target=join(import.meta.dir,"🗑️generated/menu-command-descriptor-report.json");writeFileSync(target,JSON.stringify({version:1,scope:"committed-pairs-not-live-registry",rows:out},null,2)+"\n");
for(const row of out)console.log(row.app,row.status,"missing",JSON.stringify(row.missing??[]),"labels",JSON.stringify(row.badLabels??[]),row.reason??"");
if(out.some(row=>row.status!=="descriptor-covered"))process.exitCode=1;
