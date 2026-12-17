import {spawnSync} from "node:child_process";
import {pinNativeStorageProgramV1} from "../../../🧰️programs/🟦️.ts";

const codesign="/usr/bin/codesign";

/** ✍️ Re-signs a native executable ad-hoc on macOS and does nothing anywhere else; the only place that names the macOS signing tool. See https://ss64.com/mac/codesign.html */
export function sealMacExecutableV1(binary:string,platform:string=process.platform,identifier?:string):void{
 if(platform!=="darwin")return;
 const identity=identifier===undefined?[]:["--identifier",identifier];
 const signed=spawnSync(pinNativeStorageProgramV1(codesign),["--force","--sign","-",...identity,binary],{windowsHide:true,stdio:["ignore","inherit","inherit"]});
 if(signed.status!==0)throw new Error(`codesign refused ${binary} (status ${signed.status??"unknown"})`);
}
