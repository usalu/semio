/** 🧪️ Compares strict worker graph diagnostics before and after the virtual receipt patch. */
import {applyPatch,parsePatch} from "diff";
import ts from "typescript";
import {resolve} from "node:path";
const staged=await Bun.file(new URL("actor-operation-receipt-candidate.patch",import.meta.url)).text();
const virtual=new Map<string,string>();
for(const row of parsePatch(staged)){
 const name=resolve(row.newFileName!.replace(/^b\//,"")), old=await Bun.file(name).text(), changed=applyPatch(old,row);
 if(changed===false)throw Error(`source changed: ${name}`);
 virtual.set(name,changed);
}
const cfg=ts.readConfigFile("tsconfig.json",ts.sys.readFile);if(cfg.error)throw Error(ts.flattenDiagnosticMessageText(cfg.error.messageText,"\n"));
const options=ts.parseJsonConfigFileContent(cfg.config,ts.sys,process.cwd()).options;
const worker=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts");
const roots=[...virtual.keys()].filter(name=>name.endsWith(".ts"));roots.push(worker);
const baseline=ts.createProgram(roots,options);
const signature=(d:ts.Diagnostic)=>`${d.file?.fileName??""}:${d.code}:${ts.flattenDiagnosticMessageText(d.messageText," ")}`;
const counts=new Map<string,number>();
for(const d of ts.getPreEmitDiagnostics(baseline)){const key=signature(d);counts.set(key,(counts.get(key)??0)+1);}
const host=ts.createCompilerHost(options), read=host.readFile.bind(host), get=host.getSourceFile.bind(host);
host.readFile=name=>virtual.get(resolve(name))??read(name);
host.getSourceFile=(name,lang,onError,newFile)=>{const text=virtual.get(resolve(name));return text===undefined?get(name,lang,onError,newFile):ts.createSourceFile(name,text,lang,true);};
const updated=ts.createProgram(roots,options,host,baseline), added:ts.Diagnostic[]=[];
for(const [name,text] of virtual)if(name.endsWith(".ts") && updated.getSourceFile(name)?.text!==text)throw Error(`compiler omitted staged source: ${name}`);
for(const d of ts.getPreEmitDiagnostics(updated)){const key=signature(d),n=counts.get(key)??0;if(n>0)counts.set(key,n-1);else added.push(d);}
if(added.length){console.error(ts.formatDiagnosticsWithColorAndContext(added,{getCurrentDirectory:()=>process.cwd(),getCanonicalFileName:name=>name,getNewLine:()=>"\n"}));process.exitCode=1;}
else console.log("no new strict TypeScript diagnostics in staged worker graph");
