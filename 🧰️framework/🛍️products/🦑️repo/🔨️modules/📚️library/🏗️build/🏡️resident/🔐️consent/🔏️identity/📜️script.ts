/** 🔏️ `repo <this file> status|sign|ensure|host [path...]`: `status` reports the class of the designated requirement and the recorded identity of the machine, `sign` gives the launcher seed (the default) or the named binaries the stable identity (creating the identity of the machine on first use), `ensure` is the readiness entry of the fleet host shared by the readiness stage `fleet-host` and provisioning (one progress line per step, then the typed record of `🏠️host/🚦️readiness/🧬️schema` `Record`; exit status 1 only when the host is `missing`), `host` prints the host app and the Files & Folders entries the operator switches on for it once (never Full Disk Access). `not-applicable` off macOS.
 * @see ../🏠️host/🚦️readiness/🟦️.ts */
import {refuseHeldInstallerV1} from "../../../✋️holds/🟦️.ts";
import {consentIdentityV1,protectedFolderOfV1} from "../🟨️.mjs";
import {hostPathsV1} from "../🏠️host/🟨️.mjs";
import {HOST_READINESS_POLICY_V1,hostReadinessV1,hostRequiredEntriesV1,hostStepTextV1,networkVolumeOfV1} from "../🏠️host/🚦️readiness/🟦️.ts";
import {signStableIdentityV1,signatureClassV1} from "./🟨️.mjs";
import {readMachineIdentityV1,runToolV1} from "./🗝️machine/🟨️.mjs";

const [verb="status",...named]=process.argv.slice(2),seed=consentIdentityV1()?.path,targets=named.length>0?named:seed===undefined?[]:[seed],line=(value:unknown)=>process.stdout.write(JSON.stringify(value)+"\n");
if(!["status","sign","ensure","host"].includes(verb)){process.stderr.write("usage: status|sign|ensure|host [path...] / Aufruf: status|sign|ensure|host [Pfad...]\n");process.exit(2);}
let failed=false;
if(verb==="sign")refuseHeldInstallerV1("fleet-host");
if(verb==="ensure"){
 const record=await hostReadinessV1({progress:(step,fields)=>{const text=hostStepTextV1(step,fields);process.stdout.write(`${HOST_READINESS_POLICY_V1.prefix} ${text.en} / ${text.de}\n`);}});
 line(record);
 failed=record.state==="missing";
}else if(verb==="host"){
 const paths=hostPathsV1(),store=process.env[HOST_READINESS_POLICY_V1.storeEnvironment],root=process.env[HOST_READINESS_POLICY_V1.rootEnvironment]??process.cwd();
 const network=typeof store==="string"&&store!==""&&process.platform==="darwin"&&networkVolumeOfV1(store,runToolV1(HOST_READINESS_POLICY_V1.mountTool,[]).output);
 line({app:paths.app,executable:paths.executable,signature:signatureClassV1(paths.app),required:hostRequiredEntriesV1({folder:protectedFolderOfV1(root),network})});
}else{
 const identity=readMachineIdentityV1();
 if(verb==="status")line({identity:identity===undefined?"absent":identity.sha1});
 for(const path of targets){
  const result=verb==="sign"?await signStableIdentityV1(path):undefined;
  if(result?.state==="failed")failed=true;
  line({path,signature:signatureClassV1(path),...result===undefined?{}:{result:result.state,...result.state==="failed"?{reason:result.reason}:{}}});
 }
}
process.exit(failed?1:0);
