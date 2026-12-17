/** 🔏️ `repo <this file> status|sign|ensure|host [path...]`: `status` reports the class of the designated requirement and the recorded identity of the machine, `sign` gives the launcher seed (the default) or the named binaries the stable identity (creating the identity of the machine on first use), `ensure` creates the identity and builds the host of the fleet jobs without signing anything else (what provisioning runs), `host` prints the host app that the operator grants Full Disk Access to once. A no-op off macOS. */
import {consentIdentityV1} from "../🟨️.mjs";
import {ensureHostV1,hostPathsV1} from "../🏠️host/🟨️.mjs";
import {signStableIdentityV1,signatureClassV1} from "./🟨️.mjs";
import {ensureMachineIdentityV1,readMachineIdentityV1} from "./🗝️machine/🟨️.mjs";

const [verb="status",...named]=process.argv.slice(2),seed=consentIdentityV1()?.path,targets=named.length>0?named:seed===undefined?[]:[seed],line=(value:unknown)=>process.stdout.write(JSON.stringify(value)+"\n");
if(!["status","sign","ensure","host"].includes(verb)){process.stderr.write("usage: status|sign|ensure|host [path...] / Aufruf: status|sign|ensure|host [Pfad...]\n");process.exit(2);}
let failed=false;
if(verb==="ensure"){
 const identity=await ensureMachineIdentityV1(),host=await ensureHostV1();
 line({identity:identity.state,...identity.state==="failed"?{reason:identity.reason}:{sha1:(identity as {sha1?:string}).sha1},host:host.state,...host.state==="failed"?{reason:host.reason}:{}});
 failed=identity.state==="failed"||host.state==="failed";
}else if(verb==="host"){
 const paths=hostPathsV1();line({app:paths.app,executable:paths.executable,signature:signatureClassV1(paths.app),grant:"Full Disk Access"});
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
