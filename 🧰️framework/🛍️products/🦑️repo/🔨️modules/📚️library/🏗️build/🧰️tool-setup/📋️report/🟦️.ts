import {captureOwnedCommandResultV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl, type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {profilePhaseV1} from "../../⏱️profile/🟨️.mjs";
import {TOOL_SETUP_V1,type ToolReportV1} from "../🟦️.ts";
import wire from "./🧬️schema/🔣️.json" with {type:"json"};
const protocol=wire.definitions.Protocol.const;
type Runtime=Readonly<{version:string;path:string}>;
type Report=Readonly<{version:1;exit:0|1;lines:readonly string[]}>;

/** 📋️ Renders the issued probe facts through the selected frontend without repeating any probe. */
export async function nativeToolVerificationReportV1(
    root:string,control:ResourceLeaseControl,reports:readonly ToolReportV1[],runtime:Runtime|null,environment:Readonly<Record<string,string|undefined>>,
):Promise<Report|undefined> {
    const executable=environment[protocol.environment];
    if(!executable||reports.length>protocol.maximumRows)return undefined;
    let language:string|null=null;
    try{language=resolveLanguageV1(TOOL_SETUP_V1.messages.languages,[],environment,()=>[]).language;}catch{}
    const request=JSON.stringify({version:1,language,catalogue:TOOL_SETUP_V1.messages,reports,runtime});
    if(Buffer.byteLength(request)>protocol.maximumBytes)return undefined;
    checkResourceLeaseControl(control);
    const captured=await profilePhaseV1("tools.verify.native-report",()=>captureOwnedCommandResultV1(executable,[protocol.argument],root,{
        control,env:environment,input:{version:1,text:request},output:{maximumBytes:protocol.maximumBytes,maximumLines:protocol.maximumLines},
    })).catch(error=>{
        checkResourceLeaseControl(control);
        if(control.signal.aborted)throw error;
        return undefined;
    });
    checkResourceLeaseControl(control);
    if(captured?.status!==0||captured.signal!==null)return undefined;
    try{
        const result=JSON.parse(captured.stdout);
        return result?.version===1&&Object.keys(result).length===3&&(result.exit===0||result.exit===1)
            &&Array.isArray(result.lines)&&result.lines.length<=protocol.maximumRows+4&&result.lines.every((line:unknown)=>typeof line==="string")
            ?result:undefined;
    }catch{return undefined;}
}
