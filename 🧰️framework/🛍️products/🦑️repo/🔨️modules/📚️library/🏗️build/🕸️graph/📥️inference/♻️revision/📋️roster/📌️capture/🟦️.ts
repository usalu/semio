import {lstatSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {type ScriptInvocation,checkScriptInvocation,requireIssuedScriptInvocationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {bindCapturedPhysicalSourceV1} from "../../../../../📥️inputs/🔏️revision/🟨️.mjs";
import {loadedGraphImplementationRowsV1} from "../../../../🔐️authority/🟦️.ts";
import {sectionalDigestV1} from "../../../../🕰️generations/🌍️environment/🟨️.mjs";
import {type CapturedGenerationImplementationV1} from "../../../../🕰️generations/🔌️load/🟨️.mjs";
import {implementationAuthorityFilesV1,ignoredImplementationSectionsV1,producerComponentSourceFilesV1} from "../🟨️.mjs";
import * as coordinates from "../../../📍️coordinates/📋️paths/🟨️.mjs";
import {readComponentRoster} from "../../../🪢️revision-graph/🟨️.mjs";
import manifest from "../../../🗂️components/🔣️.json" with{type:"json"};
import {declaredInferenceProtocolV1,readCapturedConformanceV1} from "../../../🔖️stamps/🟨️.mjs";
import policySchema from "./🔣️.json" with{type:"json"};

const policy=policySchema.definitions.Policy.const;
type DigestRow=Readonly<{kind:"digest";path:string;fact:Readonly<{sha256:string}>}>;

function workspacePath(root:string,path:string):string|undefined{
 const local=relative(root,path);
 return local===""||local===".."||local.startsWith(".."+sep)||isAbsolute(local)?undefined:local.split(sep).join("/");
}

function missingFile(path:string):boolean{
 const row=lstatSync(path,{throwIfNoEntry:false});
 if(row===undefined)return true;
 return row.isDirectory()&&!row.isSymbolicLink();
}

/** 📌️ Classifies only the actual held Producer Source and the local receipts keyed by its admitted bytes. */
export async function readCapturedImplementationV1(root:string,original:ScriptInvocation):Promise<CapturedGenerationImplementationV1|undefined>{
 requireIssuedScriptInvocationV1(original);
 checkScriptInvocation(original);
 const held=bindCapturedPhysicalSourceV1(root);
 if(held===undefined)return undefined;
 try{
  const {default:managers}=await import("../../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs");
  const entries=producerComponentSourceFilesV1(new URL("../../../🟨️.mjs",import.meta.url),readComponentRoster(manifest),managers.sourceFilesV1());
  const producerPaths=new Set([...entries,...implementationAuthorityFilesV1().filter(path=>!path.endsWith("taxonomy.json")).map(path=>resolve(coordinates.LIBRARY_ROOT,path))]);
  const absent=new Set<string>(),positive=new Map<string,string>(),texts=new Map<string,string>();
  let probes=0,textBytes=0;
  const checkpoint=()=>{
   checkScriptInvocation(original);
   if(++probes>policy.maximumSourceProbes)throw Error("Conformance Source probe capacity exceeded");
  };
  const lookup=(path:string)=>{
   if(workspacePath(root,path)===undefined)throw Error("Conformance Source left the held workspace");
   const saved=positive.get(path);
   if(saved!==undefined)return saved;
   checkpoint();
   const digest=held.digest(path);
   if(digest!==undefined)positive.set(path,digest);
   return digest;
  };
  const shaOf=(path:string)=>{
   const digest=lookup(path);
   if(digest===undefined)throw Error("Conformance Source is outside the admitted selection");
   return digest;
  };
  const read=(path:string)=>{
   const cached=texts.get(path);
   if(cached!==undefined)return cached;
   shaOf(path);
   const text=held.text(path,policy.maximumSourceTextFileBytes);
   if(text===undefined)throw Error("Held conformance Source text required");
   textBytes+=Buffer.byteLength(text);
   if(textBytes>policy.maximumSourceTextBytes)throw Error("Conformance Source text capacity exceeded");
   texts.set(path,text);
   return text;
  };
  const fileExists=(path:string)=>{
   if(absent.has(path))return false;
   if(lookup(path)!==undefined)return true;
   if(!missingFile(path))throw Error("Conformance Source candidate is unproven");
   absent.add(path);
   return false;
  };
  const rows:DigestRow[]=[];
  for(const row of loadedGraphImplementationRowsV1){
   const path=workspacePath(root,row.path);
   if(path===undefined)continue;
   if(shaOf(row.path)!==row.fact.sha256)throw Error("Graph authority differs from held Source");
   rows.push({...row,path});
  }
  for(const target of producerPaths){
   const path=workspacePath(root,target);
   if(path===undefined)continue;
   const ignore=ignoredImplementationSectionsV1(relative(coordinates.LIBRARY_ROOT,target));
   rows.push({kind:"digest",path,fact:{sha256:ignore?sectionalDigestV1(read(target),ignore):shaOf(target)}});
  }
  const protocol=declaredInferenceProtocolV1();
  const effective=readCapturedConformanceV1(protocol,{libraryRoot:coordinates.LIBRARY_ROOT,read,shaOf:path=>shaOf(resolve(coordinates.LIBRARY_ROOT,path)),fileExists,maximumReceiptBytes:policy.maximumReceiptBytes});
  if(effective===undefined)return undefined;
  for(const path of absent){checkScriptInvocation(original);if(!missingFile(path))return undefined;}
  const schemaSha256=shaOf(fileURLToPath(new URL("../../../🔖️stamps/🧬️schema/🔣️.json",import.meta.url)));
  checkScriptInvocation(original);
  return {mode:"captured",schemaSha256,sources:rows.map(row=>[row.path,row.fact.sha256] as const),derived:[...effective]};
 }catch{
  checkScriptInvocation(original);
  return undefined;
 }
}
