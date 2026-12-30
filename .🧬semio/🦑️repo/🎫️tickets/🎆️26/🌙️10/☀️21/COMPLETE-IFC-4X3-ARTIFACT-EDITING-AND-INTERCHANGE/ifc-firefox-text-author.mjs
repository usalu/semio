import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,readdir,realpath,writeFile} from "node:fs/promises";
import {dirname,join,resolve,sep} from "node:path";
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
/** 📝 Exercise a fresh real Firefox IFC4x3 authoring and native download. */
export async function checkTextAuthor({context,command,evaluate,until,set,click,origin,downloadEvents,downloads,pause,run}){
 const vector=JSON.parse(await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/property-text-cases.json"),"utf8"));
 assert.deepEqual(vector.valid.map(x=>x.type),["IFCTEXT","IFCIDENTIFIER"]);
 await command("browsingContext.navigate",{context,url:origin,wait:"complete"});
 await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');
 await set("language","de");
 await until('document.querySelector("#sample")?.getClientRects().length>0 && !document.querySelector("#sample").disabled');
 await click("sample");
 await until('!!document.querySelector(\'#entity option[value="16"]\') && !document.querySelector("#entity").disabled');
 await set("entity","16");
 assert.equal(await evaluate('document.querySelector(\'#create-property-type option[value="IFCTEXT"]\')?.textContent'),"Mehrzeiliger Text");
 assert.equal(await evaluate('document.querySelector(\'#create-property-type option[value="IFCIDENTIFIER"]\')?.textContent'),"Kennung");
 await evaluate('(()=>{const e=document.querySelector("#create-property summary");if(!e||!e.getClientRects().length)throw Error("missing property form");e.click();return true})()');
 await until('document.querySelector("#create-property-set")?.getClientRects().length>0');
 await set("create-property-set","ExchangeText");
 for(const entry of vector.valid){
  await set("create-property-name",entry.name);await set("create-property-type",entry.type);
  const input=entry.type==="IFCTEXT"?"create-property-text":"create-property-value";
  await until('document.getElementById('+JSON.stringify(input)+')?.getClientRects().length>0');
  await set(input,entry.value);await click("create-property-apply");
  await until('!document.querySelector("#undo").disabled && document.querySelector("#property-value").value==='+JSON.stringify(entry.value));
 }
 const start=downloadEvents.length,prior=new Set(await readdir(downloads));await click("export");let completed;
 for(let n=0;n<150&&!completed;n++){
  const events=downloadEvents.slice(start),began=events.find(e=>e.method==="browsingContext.downloadWillBegin"&&e.params.context===context);
  if(began)completed=events.find(e=>e.method==="browsingContext.downloadEnd"&&e.params.context===context&&e.params.download===began.params.download);
  if(!completed)await pause(100);
 }
 assert.equal(completed?.params.status,"complete");const names=(await readdir(downloads)).filter(n=>n.endsWith(".ifc")&&!prior.has(n));assert.equal(names.length,1);
 const path=join(downloads,names[0]);assert.equal(dirname(await realpath(path)),await realpath(downloads));if(completed.params.filepath)assert.equal(await realpath(completed.params.filepath),await realpath(path));
 const bytes=await readFile(path);assert.ok(bytes.length>0);
 const requested=process.env.IFC_FIREFOX_TEXT_CAPTURE;
 if(requested){const target=resolve(requested),generated=resolve(run,"..");assert.ok(target.startsWith(generated+sep),"capture must be inside ticket generated folder");await writeFile(target,bytes,{flag:"wx"});}
 return {edition:"IFC4X3_ADD2",occurrence:16,set:"ExchangeText",propertyTypes:vector.valid.map(x=>x.type),exportSha256:sha(bytes),bytes:bytes.length,nativeDownload:true};
}
