import {createHash} from "node:crypto";
import {join,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {graphReadCodeWatchV1} from "../../../../🕸️graph/🪪️read-identity/🟦️.ts";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import scope from "./🔣️.json" with {type:"json"};

const SERVICE_V1=fileURLToPath(new URL("../",import.meta.url));

/** 🧬️ The digest of the code that decides how a background refresh ends, read again at every call: the code the read runs and the files of this service that watch, bound and stop it. A refresh that failed waits only as long as this stays the same, so a repair of either side is tried at once.
 * @see ./🔣️.json the entries of the service */
export function graphRefreshCodeV1(ports:Readonly<{read?:()=>string;folder?:string}>={}):()=>string{
 const folder=(ports.folder??SERVICE_V1).replace(/[\\/]+$/u,"")+sep,watch=createSidecarClosureWatchV1(scope.entries.map(entry=>join(folder,entry)),[],folder,undefined,{exclude:path=>!path.startsWith(folder)});
 let own:ReturnType<typeof graphReadCodeWatchV1>|undefined;
 const read=ports.read??(():string=>(own??=graphReadCodeWatchV1()).closure().digest);
 return()=>createHash("sha256").update(read()+"\n"+watch.closure().digest).digest("hex");
}
