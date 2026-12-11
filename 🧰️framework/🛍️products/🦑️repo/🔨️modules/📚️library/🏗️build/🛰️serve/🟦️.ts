import{machinePathV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{SERVE_POLICY_V1,type ServeLanguageV1,type ServeRecordV1}from"./🧮️core/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

export*from"./🧮️core/🟦️.ts";
/** 🗣️ The bilingual texts of `repo serve`. */
export const SERVE_TEXTS_V1=bindCatalogV1("serve-command",schema.definitions.Messages.const);

/** 📍️ The folder of one serve below the machine state: journal, heartbeat, stop request, log and launch. */
export const serveDirectoryV1=(root:string,name:string):string=>machinePathV1(root,...SERVE_POLICY_V1.directory,name);
export const serveRootV1=(root:string):string=>machinePathV1(root,...SERVE_POLICY_V1.directory);

/** 📜️ The one line a human reads for a record, in the language. */
export function serveSummaryTextV1(record:ServeRecordV1,language:ServeLanguageV1):string{
 const text=(key:string,values:Record<string,string|number>={})=>handleTextV1(SERVE_TEXTS_V1,key,language,values);
 if(record.phase==="ready")return record.url===null?text("phase.ready.noaddress",{name:record.name}):text("phase.ready",{name:record.name,url:record.url});
 if(record.phase==="building")return text("phase.building",{name:record.name,bytes:record.logBytes??0});
 if(record.phase==="starting")return text("phase.starting",{name:record.name});
 if(record.phase==="stopped")return text("phase.stopped",{name:record.name});
 const failure=record.failure??"exited";
 const reason=text("reason."+failure,failure==="exited"?{code:record.exitCode??-1}:{}),first=record.firstFailure===null?"":text("first",{line:record.firstFailure});
 return text("phase.failed",{name:record.name,reason,first});
}
