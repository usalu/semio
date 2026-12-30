import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL,fileURLToPath} from "node:url";
import {execFileSync} from "node:child_process";
const {mediaFiles}=await import(pathToFileURL(resolve("formats/media.ts")));
const {prepareExport}=await import(pathToFileURL(resolve("inspection.ts")));
const dir=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const root=join(dir,"transfer");
mkdirSync(root,{recursive:true});
const load=name=>readFileSync("formats/tests/"+name);
const config=JSON.parse(readFileSync("🧪️tests/graphic-transfer.json"));
const targets=JSON.parse(readFileSync("🗿️artifacts/tendering/graphic-targets.json"));
const doc=JSON.parse(load("tender.json"));
doc.items[1].id="Custom window ID";
const sources=await Promise.all([config.onorm,config.gaeb].map(async name=>(await mediaFiles(new File([load(name)],name)))[0]));
const files=await Promise.all(config.assignments.map(async (row,i)=>({...row,bytes:new Uint8Array(await sources[i].file.arrayBuffer())})));
for(const target of targets)for(const plain of [false,true]){
 const output=join(root,target+(plain?"-plain":"")+".xml");
 const {data}=await prepareExport(doc,target,false,plain,undefined,false,undefined,false,files,true);
 writeFileSync(output,data);
 const phase=target==="gaeb"?"82":target.substring(1);
 const schema=join(dir,target.startsWith("onorm")?"onorm-media/schema_a2063_2021-03-15/onlv.xsd":"gaeb-media/34/GAEB_DA_XML_"+phase+"_3.4_2026-09.xsd");
 execFileSync("xmllint",["--nonet","--noout","--schema",schema,output],{stdio:"inherit"});
}
