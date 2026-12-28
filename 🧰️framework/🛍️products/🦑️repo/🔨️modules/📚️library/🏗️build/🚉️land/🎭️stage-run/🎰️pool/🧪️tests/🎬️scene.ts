import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {STAGE_RUN_PROTOCOL_V1,type StageRunPortsV1,type StageRunRequestV1} from "../../🟦️.ts";
import {STAGE_POOL_POLICY_V1} from "../🟦️.ts";
import {landHashV1,readLandPolicyV1} from "../../../🟦️.ts";

export const put=(root:string,path:string,text:string):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
export const LIVE={"✏️s/keep.txt":"keep\n","✏️s/changed.txt":"live\n","✏️s/gone.txt":"gone\n","✏️s/dir/inner.txt":"inner\n",".🧬semio/🌐hub/heavy.bin":"heavy\n",".🧬semio/🦑️repo/🎫️tickets/T/input.ts":"export const input=1;\n",".🧬semio/🦑️repo/🎫️tickets/U/other.ts":"export const other=1;\n",".🧬semio/🦑️repo/note.md":"note\n","MODULE.bazel":"\n"} as const;
export const liveTree=(directory:string):string=>{const live=join(directory,"live");for(const [path,text] of Object.entries(LIVE))put(live,path,text);return live;};
export function stageFolder(directory:string,name:string,live:string,writes:Readonly<Record<string,string>>={},deletes:readonly string[]=[]):string{
 const stage=join(directory,name),bases:Record<string,string|null>={};
 rmSync(stage,{recursive:true,force:true});mkdirSync(join(stage,"tree"),{recursive:true});
 for(const [path,text] of Object.entries(writes)){put(stage,"tree/"+path,text);bases[path]=path in LIVE?landHashV1(Buffer.from((LIVE as Record<string,string>)[path]!)):null;}
 for(const path of deletes)bases[path]=landHashV1(Buffer.from((LIVE as Record<string,string>)[path]!));
 writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:name,lane:"agent",title:name,bases,deletes}));
 return stage;
}
export const request=(live:string,stage:string,notice:(line:string)=>void=()=>{},signal?:AbortSignal):StageRunRequestV1=>({root:live,directory:stage,files:[],language:"en",environment:{},notice,...signal?{signal}:{}});
export const ports=(directory:string,count:number=1,extra:Partial<StageRunPortsV1>={}):StageRunPortsV1=>({rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),pool:{...STAGE_POOL_POLICY_V1,count,pollMilliseconds:20},build:(async(_root:string,overlay:string)=>{mkdirSync(overlay,{recursive:true});}) as never,...extra});
export const deaf={excluder:()=>()=>false,cursor:async()=>({epoch:"0123456789abcdef",seq:1}),since:async():Promise<never>=>{throw new Error("deaf");}};
export const still={excluder:()=>()=>false,cursor:async()=>({epoch:"0123456789abcdef",seq:1}),since:async()=>({exact:true as const,cursor:{epoch:"0123456789abcdef",seq:1},rows:[]})};
