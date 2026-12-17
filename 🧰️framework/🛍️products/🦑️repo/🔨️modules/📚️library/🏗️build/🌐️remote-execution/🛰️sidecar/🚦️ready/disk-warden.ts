import {existsSync,readFileSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {nativeRepoLayoutV1} from "../../../../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import {readDiskWatermarkStateV1,type DiskWatermarkStateV1} from "../../../🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {hostWardenDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";

/** 💽️ Defers optional Green and workspace work at an enforced hard host watermark. */
export function readyBackgroundDiskDeferredV1(input:Readonly<{green:boolean;workspace:boolean;marker:boolean;repo:boolean;generation:boolean;prior:boolean;inflight:boolean;mode:string;enabled:boolean;level:string}>):boolean{return(input.green||input.workspace)&&input.marker&&input.repo&&input.generation&&input.prior&&!input.inflight&&input.mode==="enforce"&&input.enabled&&input.level==="hard";}

/** 🌊️ Reads the current validated host disk watermark without trusting future timestamps. */
export function readReadyDiskWardenV1(environment:Readonly<Record<string,string|undefined>>,now:number):DiskWatermarkStateV1|null{const state=readDiskWatermarkStateV1(hostWardenDirectoryV1(hostCapacityDirectoryV1(environment)),now);return state!==null&&state.atMs<=now?state:null;}

/** 🧾️ Requires observed prior readiness and a present managed installation before deferring a stage. */
export function readyWrapperDiskDeferredV1(input:Readonly<{stage:string;green:boolean;workspace:boolean;record:string;now:number;environment:Readonly<Record<string,string|undefined>>;platform:NodeJS.Platform;home:string;stateName:string;markerName:string}>):boolean{
 try{
  const state=JSON.parse(readFileSync(join(dirname(input.record),input.stateName),"utf8"));
  const ready=typeof state.readyMs==="number"&&Number.isFinite(state.readyMs)&&state.readyMs>0&&state.readyMs<=input.now;
  const marker=existsSync(join(dirname(dirname(input.record)),input.markerName));
  const layout=nativeRepoLayoutV1(input.platform,input.home,input.environment.LOCALAPPDATA??"");
  const current=JSON.parse(readFileSync(join(layout.root,"current.json"),"utf8"));
  const generation=typeof current.generation==="string"&&/^[a-f0-9]{64}$/u.test(current.generation);
  const repo=statSync(layout.executable).isFile();
  const disk=readReadyDiskWardenV1(input.environment,input.now);
  return readyBackgroundDiskDeferredV1({green:input.green,workspace:input.workspace,marker,repo,generation,prior:ready,inflight:false,mode:disk?.mode??"",enabled:disk?.enabled===true,level:disk?.level??""});
 }catch{return false;}
}
