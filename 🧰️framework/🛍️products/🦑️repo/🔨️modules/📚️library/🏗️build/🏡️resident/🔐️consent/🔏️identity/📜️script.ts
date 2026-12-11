/** 🔏️ `repo <this file> status|sign [path...]`: reports the class of the designated requirement of the consent binaries and gives the launcher seed (the default) or the named binaries the stable identity. A no-op off macOS. */
import {consentIdentityV1} from "../🟨️.mjs";
import {signStableIdentityV1,signatureClassV1} from "./🟨️.mjs";

const [verb="status",...named]=process.argv.slice(2),seed=consentIdentityV1()?.path,targets=named.length>0?named:seed===undefined?[]:[seed];
if(verb!=="status"&&verb!=="sign"){process.stderr.write("usage: status|sign [path...] / Aufruf: status|sign [Pfad...]\n");process.exit(2);}
let failed=false;
for(const path of targets){
 const result=verb==="sign"?signStableIdentityV1(path):undefined;
 if(result?.state==="failed")failed=true;
 process.stdout.write(JSON.stringify({path,signature:signatureClassV1(path),...result===undefined?{}:{result:result.state,...result.state==="failed"?{reason:result.reason}:{}}})+"\n");
}
process.exit(failed?1:0);
