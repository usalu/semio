import {profileCurrentPhaseV1,profilePhaseV1,profileRoundTripV1} from "../🟨️.mjs";
import {runtimeSleepV1,runtimeSpawnSyncV1} from "../../../../../../../🔨️modules/⚙️runtime/🟦️.ts";

if(import.meta.main){
 if(process.argv[2]==="process"){
  await profilePhaseV1("test.outer",async()=>{runtimeSpawnSyncV1([process.execPath,"-e","0"]);await runtimeSleepV1(5);});
 }else if(process.argv[2]==="timing"){
  profilePhaseV1("a.b",()=>{profileRoundTripV1("graph-service");});
  console.log(profileCurrentPhaseV1());
 }else throw Error("Unknown profile child");
}
