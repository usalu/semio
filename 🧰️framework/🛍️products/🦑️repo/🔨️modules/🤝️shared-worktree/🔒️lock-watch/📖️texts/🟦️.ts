/** 📖️ One row of the lock watch in words, in the language asked for. */
import texts from "./🔣️.json" with {type:"json"};
import type {LockRowV1} from "../🟦️.ts";

export type LockLanguageV1="en"|"de";

export const LOCK_LANGUAGES_V1=texts.languages as readonly LockLanguageV1[];

/** 🔤️ One message with its values filled in. */
export const lockTextV1=(language:LockLanguageV1,key:string,values:Readonly<Record<string,unknown>>):string=>(texts.messages as Record<string,Record<LockLanguageV1,string>>)[key]![language].replace(/\{(\w+)\}/gu,(_,name)=>String(values[name]));

/** 🗣️ Renders `row`; a misfit names its first line and how many more there are. */
export function lockRowTextV1(language:LockLanguageV1,row:LockRowV1):string{
 if(row.kind==="misfit"){
  const[manifest,line]=row.lines[0]!,brought=row.atMs===undefined?lockTextV1(language,"brought.unknown",{}):lockTextV1(language,"brought",{machine:row.machine,time:new Date(row.atMs).toISOString()});
  return lockTextV1(language,"misfit",{workspace:row.workspace,line,manifest,more:row.count-1,brought});
 }
 if(row.kind==="left-out")return lockTextV1(language,"left-out",{workspace:row.workspace,problems:row.problems.map(problem=>lockTextV1(language,"problem."+problem.code,problem)).join("; ")});
 if(row.kind==="index"||row.kind==="offline")return lockTextV1(language,row.kind,{names:row.names.join(", ")});
 if(row.kind==="stage")return lockTextV1(language,"stage."+row.action,row);
 const known="detail" in row&&["no-index","not-root","no-answer"].includes(row.detail);
 return lockTextV1(language,row.kind,known?{...row,detail:lockTextV1(language,"detail."+row.detail,{})}:row);
}
