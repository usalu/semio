import {takeDiskWatermarkLeaseV1} from "../../🔌️real/🟦️.ts";

const ownership=takeDiskWatermarkLeaseV1(process.argv[2]!);
process.stdout.write(ownership===undefined?"busy\n":"held\n");
if(ownership!==undefined){
 try{await Bun.stdin.text();}finally{ownership.release();}
}
